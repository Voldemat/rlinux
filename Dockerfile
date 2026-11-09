ARG ALPINE_VERSION=3.24.3
ARG ROOT_PARTUUID=5d9a6b8e-2f4c-4c1e-9a3b-7e1f0c2d4b6a

FROM alpine:${ALPINE_VERSION} as linux-source
ARG KERNEL_VERSION=7.3.1
RUN mkdir /linux && \
    wget -O - https://cdn.kernel.org/pub/linux/kernel/v7.x/linux-7.3.1.tar.xz | \
    tar -xJ -C /linux --strip-components=1

FROM rust:1.99.1-alpine AS rinit-build
WORKDIR /usr/local/app/
COPY ./rinit ./
RUN cd /usr/local/app/bootstrap-selinux && \
    cargo build --release && \
    cd /usr/local/app/rinit && \
    cargo build --release

FROM alpine:${ALPINE_VERSION} AS rootfs
RUN echo "https://dl-cdn.alpinelinux.org/alpine/edge/testing" >> \
    /etc/apk/repositories && \
    apk add --no-cache secilc openssl ima-evm-utils erofs-utils python3
RUN mkdir -p \
    /rootfs/sbin \
    /rootfs/sdev \
    /rootfs/selinux \
    /rootfs/mnt && \
    mknod -m 600 /rootfs/sdev/kmsg c 1 11
COPY --from=rinit-build /usr/local/app/bootstrap-selinux/target/release/bootstrap-selinux /rootfs/sbin/bootstrap-selinux
COPY --from=rinit-build /usr/local/app/rinit/target/release/rinit /rootfs/sbin/rinit
RUN --mount=type=bind,source=./selinux/policy.cil,target=/policy.cil \
    --mount=type=bind,source=./selinux/file_labels,target=/file_labels \
    --mount=type=bind,source=./tools/mktar.py,target=/mktar.py \
    secilc -o /rootfs/selinux/policy -f /dev/null /policy.cil && \
    python3 /mktar.py /rootfs /file_labels | \
        mkfs.erofs --tar=f -T0 -L root rootfs.img

FROM alpine:${ALPINE_VERSION} AS linux-build
RUN apk --no-cache add make gcc lld llvm clang musl-dev linux-headers flex bison \
    elfutils-dev findutils coreutils diffutils perl openssl-dev
WORKDIR /build
ARG ROOT_PARTUUID
ENV CC=clang
ENV LLVM=1
RUN --mount=type=bind,from=linux-source,source=/linux,target=/linux \
    --mount=type=bind,source=./kernel/defconfig,target=/tmp/.config \
    cp /tmp/.config .config && \
    printf '%s\n' \
    "CONFIG_CMDLINE=\"root=PARTUUID=${ROOT_PARTUUID} rootfstype=erofs rootwait lockdown=confidentiality acpi_force_table_verification init=/sbin/bootstrap-selinux\"" \
    'CONFIG_CMDLINE_FORCE=y' >> .config && \
    make -C /linux O=/build olddefconfig && \
    make -C /linux O=/build -j"$(nproc)" vmlinuz.efi && \
    mv arch/arm64/boot/vmlinuz.efi /vmlinuz.efi

FROM alpine:${ALPINE_VERSION} AS image
ARG ROOT_PARTUUID
ARG VERITY_PARTUUID
RUN apk --no-cache add dosfstools mtools sfdisk qemu-img sbsigntool gettext-envsubst
RUN --mount=type=bind,from=linux-build,source=/vmlinuz.efi,target=/vmlinuz.efi \
    --mount=type=bind,from=rootfs,source=/,target=/rootfs \
    --mount=type=bind,source=./gpt/header,target=/gpt-header \
    --mount=type=secret,id=db_key,required=true \
    --mount=type=bind,source=./secure-boot/keys/db.crt,target=/db.crt \
    truncate -s 64M esp.img && \
    mkfs.vfat -F 32 -n ESP esp.img && \
    mmd -i esp.img ::/EFI ::/EFI/BOOT && \
    sbsign \
        --key /run/secrets/db_key \
        --cert /db.crt \
        --output BOOTAA64.EFI \
        /vmlinuz.efi && \
    mcopy -i esp.img BOOTAA64.EFI ::/EFI/BOOT/BOOTAA64.EFI && \
    ROOTFS_BYTES=$(stat -c %s /rootfs/rootfs.img) && \
    ROOTFS_MB=$(( (ROOTFS_BYTES + 1048575) / 1048576 )) && \
    export ROOT_PARTITION_SIZE=$(( ROOTFS_MB * 2048 )) && \
    export ROOT_PARTITION_UUID="$ROOT_PARTUUID" && \
    export DISK_SIZE_MB=$(( 1 + 64 + ROOTFS_MB + 1 )) && \
    truncate -s ${DISK_SIZE_MB}M disk.raw && \
    envsubst < /gpt-header | \
        sfdisk --sector-size=512 --no-reread --no-tell-kernel disk.raw \
    && dd if=esp.img of=disk.raw bs=1M seek=1 conv=notrunc \
    && dd if=/rootfs/rootfs.img of=disk.raw bs=1M seek=65 conv=notrunc \
    && qemu-img convert -c -O qcow2 disk.raw /image.qcow2

FROM scratch AS out
COPY --from=image /image.qcow2 /image.qcow2
