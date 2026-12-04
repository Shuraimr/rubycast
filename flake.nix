{
  # rubycast development environment (Nix flake).
  #
  # Why: Tauri needs Rust, Node and the Linux WebKit libraries; installing them by hand differs from machine to machine,
  # here they are pinned. A plain desktop app: no Android targets, SDK or JDK. GStreamer IS needed: WebKitGTK decodes the
  # phone's H.264 stream for WebCodecs (in-app mirroring) through GStreamer plugins (appsink, h264parse, avdec_h264).
  # `android-tools` is deliberately NOT here: the system already has /usr/bin/adb and we must use exactly one adb
  # (two adb versions restart each other's server and drop every wireless connection). The app hands that one adb to
  # scrcpy through the ADB environment variable.
  #
  # rubycast geliştirme ortamı (Nix flake).
  #
  # Neden: Tauri; Rust, Node ve Linux WebKit kütüphanelerini ister; bunları elle kurmak makineden makineye değişir,
  # burada sabitlenir. Sade bir masaüstü uygulaması: Android hedefi, SDK, JDK yok. GStreamer GEREKİR: WebKitGTK telefonun
  # H.264 akışını WebCodecs için (uygulama içi yansıtma) GStreamer eklentileriyle çözer (appsink, h264parse, avdec_h264).
  # `android-tools` bilerek YOK: sistemde zaten /usr/bin/adb var ve tek bir adb kullanmalıyız (iki farklı adb sürümü
  # birbirinin sunucusunu yeniden başlatır, bütün kablosuz bağlantılar düşer). Uygulama o tek adb'yi scrcpy'ye ADB ortam
  # değişkeniyle verir.
  #
  # Kullanım / Usage:
  #   nix develop                       -> shell with every tool / bütün araçları içeren kabuk
  #   nix develop -c npm run tauri dev  -> desktop app / masaüstü uygulaması
  description = "rubycast: Android ekran yansıtma (Tauri 2 + Svelte 5 + scrcpy)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = { url = "github:oxalica/rust-overlay"; inputs.nixpkgs.follows = "nixpkgs"; };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      sistem = "x86_64-linux";
      pkgs = import nixpkgs {
        system = sistem;
        overlays = [ rust-overlay.overlays.default ];
      };
      # Stable Rust for the desktop only / Yalnızca masaüstü için kararlı Rust
      rust = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" "rust-analyzer" "clippy" ];
      };
    in {
      devShells.${sistem}.default = pkgs.mkShell {
        # scrcpy: the mirroring tool itself. / scrcpy: yansıtma aracının kendisi.
        nativeBuildInputs = with pkgs; [ rust nodejs_22 pkg-config cargo-tauri scrcpy ];
        # Linux desktop (WebKitGTK) libraries / Linux masaüstü (WebKitGTK) kütüphaneleri
        buildInputs = with pkgs; [ webkitgtk_4_1 gtk3 libsoup_3 glib-networking librsvg openssl dbus ]
          # GStreamer plugins for WebCodecs video decoding / WebCodecs görüntü çözümü için GStreamer eklentileri
          ++ (with pkgs.gst_all_1; [ gstreamer gst-plugins-base gst-plugins-good gst-plugins-bad gst-libav ]);
        shellHook = ''
          # TLS for WebKitGTK inside the Nix shell / Nix kabuğunda WebKitGTK için TLS
          export GIO_MODULE_DIR=${pkgs.glib-networking}/lib/gio/modules/
          # Only the Nix GStreamer plugins (the system's may be another GStreamer version)
          # Yalnızca Nix'in GStreamer eklentileri (sistemdekiler başka bir GStreamer sürümü olabilir)
          # Host NVIDIA driver for Nix's WebKitGTK. WebKit's GStreamer video decoder (WebCodecs) needs an EGL display; Nix's
          # libglvnd only looks in Nix paths, finds no driver and WebKitWebProcess aborts (blank grey window). On a non-NixOS
          # system with the proprietary NVIDIA driver we expose ONLY the host's NVIDIA libraries (symlinks in one folder),
          # not all of /usr/lib64, so Nix programs keep their own glibc and Mesa.
          # Nix'teki WebKitGTK için sistemdeki NVIDIA sürücüsü. WebKit'in GStreamer görüntü çözücüsü (WebCodecs) bir EGL ekranı
          # ister; Nix'in libglvnd'si yalnız Nix yollarına bakar, sürücü bulamaz ve WebKitWebProcess çöker (boş gri pencere).
          # NixOS olmayan, özel NVIDIA sürücülü bir sistemde YALNIZCA sistemin NVIDIA kütüphanelerini (tek klasörde bağlantı)
          # açarız, bütün /usr/lib64'ü değil; böylece Nix programları kendi glibc ve Mesa'larını kullanmayı sürdürür.
          if [ -f /usr/share/glvnd/egl_vendor.d/10_nvidia.json ] && [ ! -e /run/opengl-driver ]; then
            nv="''${XDG_RUNTIME_DIR:-/tmp}/rubycast-nvidia"
            mkdir -p "$nv/gbm"
            for f in /usr/lib64/libEGL_nvidia.so* /usr/lib64/libGLX_nvidia.so* /usr/lib64/libnvidia-*.so*; do
              [ -e "$f" ] && ln -sf "$f" "$nv/"
            done
            [ -e /usr/lib64/gbm/nvidia-drm_gbm.so ] && ln -sf /usr/lib64/gbm/nvidia-drm_gbm.so "$nv/gbm/"
            export __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/10_nvidia.json
            export __EGL_EXTERNAL_PLATFORM_CONFIG_DIRS=/usr/share/egl/egl_external_platform.d
            export GBM_BACKENDS_PATH="$nv/gbm" GBM_BACKEND=nvidia-drm
            export LD_LIBRARY_PATH="$nv''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
          fi
          export GST_PLUGIN_SYSTEM_PATH_1_0=${pkgs.lib.makeSearchPath "lib/gstreamer-1.0" (with pkgs.gst_all_1; [ gstreamer gst-plugins-base gst-plugins-good gst-plugins-bad gst-libav ])}
        '';
      };
    };
}
