# Construye el AppImage sin ensuciar el sistema anfitrión.
# Desde la raíz del proyecto:
#   docker build -f linux/Dockerfile -t streamdeck-appimage .
#   docker run --rm -v "$PWD/linux/out:/out" streamdeck-appimage
FROM rust:1-bookworm

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential pkg-config curl ca-certificates file libfuse2 \
        libgtk-3-dev libayatana-appindicator3-dev libx11-dev \
        libxkbcommon-dev libwayland-dev libdbus-1-dev libudev-dev \
        xdg-utils \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /src
COPY . /src
RUN bash linux/build-appimage.sh /out

CMD ["/bin/bash"]
