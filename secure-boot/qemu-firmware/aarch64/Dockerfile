FROM debian:trixie-slim as build
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        qemu-efi-aarch64 python3-virt-firmware && \
    rm -rf /var/lib/apt/lists/*
RUN --mount=type=secret,id=owner.guid,required \
    --mount=type=secret,id=PK.crt,required \
    --mount=type=secret,id=KEK.crt,required \
    --mount=type=secret,id=db.crt,required \
    G=$(cat /run/secrets/owner.guid) && \
    virt-fw-vars \
        --input /usr/share/AAVMF/AAVMF_VARS.fd \
        --output /AAVMF_VARS.fd \
        --set-pk "$G" /run/secrets/PK.crt \
        --add-kek "$G" /run/secrets/KEK.crt \
        --add-db "$G" /run/secrets/db.crt --secure-boot

FROM scratch
COPY --from=build /AAVMF_VARS.fd /AAVMF_VARS.fd
COPY --from=build /usr/share/AAVMF/AAVMF_CODE.secboot.fd /AAVMF_CODE.fd
