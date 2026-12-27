ARG ALPINE_VERSION=3.25.0
ARG ROOT_PARTUUID=5d9a6b8e-2f4c-4c1e-9a3b-7e1f0c2d4b6a
ARG VERITY_PARTUUID=b7e1bf1a-dbfe-4883-8796-8f7ba47b6c48

FROM alpine:${ALPINE_VERSION} as linux-source
RUN apk add --no-cache gnupg xz
ARG KERNEL_VERSION=7.3.1
RUN --mount=type=bind,source=./kernel-signing-keys.gpg,target=/keys.gpg \
    URL=https://cdn.kernel.org/pub/linux/kernel/v${KERNEL_VERSION%%.*}.x/linux-${KERNEL_VERSION} && \
    wget -O - "${URL}.tar.xz" | xz -d > linux.tar && \
    wget -O /linux.tar.sign "${URL}.tar.sign" && \
    gpgv --keyring /keys.gpg /linux.tar.sign /linux.tar && \
    mkdir /linux && tar -xf /linux.tar -C /linux --strip-components=1 && \
    rm /linux.tar /linux.tar.sign


FROM alpine:${ALPINE_VERSION} AS linux-prebuild
RUN apk --no-cache add make gcc lld llvm clang musl-dev linux-headers flex bison \
    elfutils-dev findutils coreutils diffutils perl openssl-dev
WORKDIR /build
ENV CC=clang
ENV LLVM=1
RUN --mount=type=bind,from=linux-source,source=/linux,target=/linux \
    --mount=type=bind,source=./kernel.defconfig,target=/tmp/.config \
    --mount=type=bind,source=./ipe.policy,target=/tmp/ipe.policy \
    cp /tmp/.config .config && \
    cp /tmp/ipe.policy /ipe.policy && \
    printf '%s\n' \
    'CONFIG_IPE_BOOT_POLICY=/ipe.policy' \
    'CONFIG_CMDLINE="<placeholder>"' \
    'CONFIG_CMDLINE_FORCE=y' >> .config && \
    make -C /linux O=/build olddefconfig && \
    make -C /linux O=/build -j"$(nproc)" Image

FROM rust:1.99.1-alpine AS seccomp-build
WORKDIR /usr/local/app/seccomp/bin
COPY ./bin/init/rinitlib/Cargo.toml \
     ./bin/init/rinitlib/Cargo.lock /usr/local/app/rinitlib/
COPY ./bin/init/seccomp/lib/Cargo.toml \
     ./bin/init/seccomp/lib/Cargo.lock /usr/local/app/seccomp/lib/
COPY ./bin/init/seccomp/bin/Cargo.toml \
     ./bin/init/seccomp/bin/Cargo.lock ./
RUN mkdir src && \
    echo "fn main() {}" > ./src/main.rs && \
    mkdir /usr/local/app/seccomp/lib/src && \
    echo "fn main() {}" > /usr/local/app/seccomp/lib/src/lib.rs && \
    mkdir /usr/local/app/rinitlib/src && \
    echo "fn main() {}" > /usr/local/app/rinitlib/src/lib.rs && \
    cargo build --release && \
    cargo clean --release -p seccomp -p seccompiler -p rinitlib
COPY ./bin/init/rinitlib/ /usr/local/app/rinitlib/
COPY ./bin/init/seccomp/lib/ /usr/local/app/seccomp/lib/
COPY ./bin/init/seccomp/bin/ ./
RUN cargo build --release && mv ./target/release/seccompiler /main

FROM rust:1.99.1-alpine AS bootstrap-selinux-build
WORKDIR /usr/local/app/bootstrap-selinux
COPY ./bin/init/bootstrap-selinux/Cargo.toml \
     ./bin/init/bootstrap-selinux/Cargo.lock ./
COPY ./bin/init/rinitlib/Cargo.toml \
     ./bin/init/rinitlib/Cargo.lock /usr/local/app/rinitlib/
RUN mkdir src && \
    echo "fn main() {}" > ./src/main.rs && \
    mkdir /usr/local/app/rinitlib/src && \
    echo "fn main() {}" > /usr/local/app/rinitlib/src/lib.rs && \
    cargo build --release && \
    cargo clean --release -p bootstrap-selinux -p rinitlib
COPY ./bin/init/rinitlib/ /usr/local/app/rinitlib/
COPY ./bin/init/bootstrap-selinux/ ./
RUN cargo build --release && mv ./target/release/bootstrap-selinux /main

FROM rust:1.99.1-alpine AS rinit-build
WORKDIR /usr/local/app/rinit
COPY ./bin/init/rinitlib/Cargo.toml \
     ./bin/init/rinitlib/Cargo.lock /usr/local/app/rinitlib/
COPY ./bin/init/seccomp/lib/Cargo.toml \
     ./bin/init/seccomp/lib/Cargo.lock /usr/local/app/seccomp/lib/
COPY ./bin/init/rinit/Cargo.toml \
     ./bin/init/rinit/Cargo.lock ./
RUN mkdir src && \
    echo "fn main() {}" > ./src/main.rs && \
    mkdir /usr/local/app/rinitlib/src && \
    echo "fn main() {}" > /usr/local/app/rinitlib/src/lib.rs && \
    mkdir /usr/local/app/seccomp/lib/src && \
    echo "fn main() {}" > /usr/local/app/seccomp/lib/src/lib.rs && \
    cargo build --release && \
    cargo clean --release -p rinit -p rinitlib -p seccomp
COPY ./bin/init/rinitlib/ /usr/local/app/rinitlib/
COPY ./bin/init/seccomp/lib/ /usr/local/app/seccomp/lib/
COPY ./bin/init/rinit/ ./
RUN cargo build --release && mv ./target/release/rinit /main

FROM rust:1.99.1-alpine AS sshd-build
WORKDIR /usr/local/app/
COPY ./bin/sshd/Cargo.toml \
     ./bin/sshd/Cargo.lock ./
RUN mkdir src && \
    echo "fn main() {}" > ./src/main.rs && \
    cargo build --release
COPY ./bin/sshd/ ./
RUN cargo build --release && mv ./target/release/sshd /main

FROM alpine:${ALPINE_VERSION} AS rootfs
RUN echo "https://dl-cdn.alpinelinux.org/alpine/edge/testing" >> \
    /etc/apk/repositories && \
    apk add --no-cache secilc openssl ima-evm-utils erofs-utils python3 cryptsetup
RUN mkdir -p \
    /rootfs/sbin \
    /rootfs/sdev \
    /rootfs/selinux \
    /rootfs/etc \
    /rootfs/mnt && \
    mknod -m 600 /rootfs/sdev/kmsg c 1 11 && \
    mknod -m 600 /rootfs/sdev/null c 1 3
COPY --from=bootstrap-selinux-build /main /rootfs/sbin/bootstrap-selinux
COPY --from=rinit-build /main /rootfs/sbin/rinit
COPY --from=sshd-build /main /rootfs/sbin/sshd
COPY ./config/rinit.yaml /rootfs/rinit.yaml
COPY ./config/services/sshd/service.yaml /rootfs/etc/services/sshd.yaml
COPY ./config/services/sshd/config.yaml /rootfs/etc/sshd/config.yaml
RUN --mount=type=bind,source=./config/selinux/policy/,target=/policy/ \
    --mount=type=bind,source=./config/selinux/file_labels,target=/file_labels \
    --mount=type=bind,source=./config/services/sshd/seccomp.yaml,target=/sshd-seccomp.yaml \
    --mount=type=bind,source=./tools/mktar.py,target=/mktar.py \
    --mount=type=bind,from=seccomp-build,source=/main,target=/bin/seccompiler \
    seccompiler \
        --config-path=/sshd-seccomp.yaml \
        --target-arch=aarch64 \
        --output-path=/rootfs/etc/sshd/seccomp.cbpf \
        --output-overwrite=false && \
    secilc -o /rootfs/selinux/policy -f /dev/null /policy/*.cil && \
    python3 /mktar.py /rootfs /file_labels | \
        mkfs.erofs --tar=f -T0 -L root /rootfs.img && \
    DATA_BYTES=$(stat -c %s /rootfs.img) && \
    [ $(( DATA_BYTES % 4096 )) -eq 0 ] && \
    DATA_BLOCKS=$(( DATA_BYTES / 4096 )) && \
    SALT=e5164754c4374d0488c1ff486b004a38 && \
    veritysetup format /rootfs.img /rootfs-verity.img \
        --no-superblock \
        --hash=blake2b-512 \
        --data-block-size=4096 \
        --hash-block-size=4096 \
        --data-blocks=$DATA_BLOCKS \
        --salt=$SALT \
        --root-hash-file=/roothash && \
    echo "DATA_BLOCKS=$DATA_BLOCKS" >> /verity.env && \
    echo "SALT=$SALT" >> /verity.env && \
    echo "ROOT_HASH=$(cat /roothash)" >> /verity.env

FROM linux-prebuild AS linux-build
ARG ROOT_PARTUUID
ARG VERITY_PARTUUID
RUN --mount=type=bind,from=linux-source,source=/linux,target=/linux \
    --mount=type=bind,from=rootfs,source=/verity.env,target=/verity.env \
    . /verity.env && \
    DM="root,,,ro,0 $((DATA_BLOCKS * 8)) verity 1 PARTUUID=${ROOT_PARTUUID} PARTUUID=${VERITY_PARTUUID} 4096 4096 ${DATA_BLOCKS} 0 blake2b-512 ${ROOT_HASH} ${SALT} 1 panic_on_corruption" && \
    CMDLINE="dm-mod.create=\\\"${DM}\\\" dm-mod.waitfor=PARTUUID=${ROOT_PARTUUID},PARTUUID=${VERITY_PARTUUID} root=/dev/dm-0 rootfstype=erofs ro lockdown=confidentiality acpi_force_table_verification init=/sbin/bootstrap-selinux audit=1" && \
    sed -i '/^CONFIG_CMDLINE=/d' .config && \
    sed -i "s/\${ROOT_HASH}/${ROOT_HASH}/" /ipe.policy && \
    printf 'CONFIG_CMDLINE="%s"\n' "$CMDLINE" >> .config && \
    make -C /linux O=/build -j"$(nproc)" vmlinuz.efi && \
    mv arch/arm64/boot/vmlinuz.efi /vmlinuz.efi

FROM alpine:${ALPINE_VERSION} AS image
RUN apk --no-cache add dosfstools mtools sfdisk qemu-img sbsigntool gettext-envsubst
ARG ROOT_PARTUUID
ARG VERITY_PARTUUID
RUN --mount=type=bind,from=linux-build,source=/vmlinuz.efi,target=/vmlinuz.efi \
    --mount=type=bind,from=rootfs,source=/,target=/rootfs \
    --mount=type=bind,source=./gpt.header,target=/gpt-header \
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
    VERITY_BYTES=$(stat -c %s /rootfs/rootfs-verity.img) && \
    VERITY_MB=$(( (VERITY_BYTES + 1048575) / 1048576 )) && \
    export ROOT_PARTITION_SIZE=$(( ROOTFS_MB * 2048 )) && \
    export ROOT_PARTITION_UUID="$ROOT_PARTUUID" && \
    export VERITY_START=$(( (1 + 64 + ROOTFS_MB) * 2048 )) && \
    export VERITY_PARTITION_SIZE=$(( VERITY_MB * 2048 )) && \
    export VERITY_PARTITION_UUID="$VERITY_PARTUUID" && \
    export DISK_SIZE_MB=$(( 1 + 64 + ROOTFS_MB + VERITY_MB + 1 )) && \
    truncate -s ${DISK_SIZE_MB}M disk.raw && \
    envsubst < /gpt-header | cat && \
    envsubst < /gpt-header | \
        sfdisk --sector-size=512 --no-reread --no-tell-kernel disk.raw && \
    dd if=esp.img of=disk.raw bs=1M seek=1 conv=notrunc && \
    dd if=/rootfs/rootfs.img of=disk.raw bs=1M seek=65 conv=notrunc && \
    dd if=/rootfs/rootfs-verity.img of=disk.raw bs=1M seek=$(( 1 + 64 + ROOTFS_MB )) conv=notrunc && \
    qemu-img convert -c -O qcow2 disk.raw /image.qcow2

FROM scratch AS out
COPY --from=image /image.qcow2 /image.qcow2
