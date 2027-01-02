# Tornado

[![Görüntülenme](https://hits.sh/github.com/yusi1995/tornado.svg?label=g%C3%B6r%C3%BCnt%C3%BClenme&color=ffcc22)](https://hits.sh/github.com/yusi1995/tornado/) ![İndirme](https://img.shields.io/github/downloads/yusi1995/tornado/total?label=indirme&color=ffcc22)

Oyunu Windows'ta doğrudan çalıştırır. Arada çeviri katmanı yoktur: motor, oyunun görüntüsünü doğrudan ekran kartına çizer.
Runs the game directly on Windows. There is no translation layer: the engine draws straight to the graphics card.

![Tornado](docs/oyna.png)

| Ayarlar | Kare üretme |
|---|---|
| ![Ayarlar](docs/ayarlar.png) | ![Kare üretme](docs/kare-uretme.png) |
| **Oyun içi menü (F10) ve FPS (F9)** | **Modlar** |
| ![Oyun içi menü](docs/oyun-ici.png) | ![Modlar](docs/modlar.png) |
| **Hazırlanıyor** | **Kayıtlar** |
| ![Hazırlanıyor](docs/hazirlaniyor.png) | ![Kayıtlar](docs/kayitlar.png) |

## Türkçe

- **Hazırsa iner:** ana ekrandaki hortum, shader hazırlığı ilerledikçe yere iner.
- **Ayarlar:** üç hazır seçim ve her biri Türkçe açıklanan ayarlar.
- **Büyütme:** DLSS, FSR ve XeSS. Oyun içinde F10 ile de değişir.
- **Kare üretme:** 2x, 3x, 4x, 6x. RTX 20 ve 30'da MFG-Unlocker ile çalışır.
- **Modlar:** `mods` klasöründekileri ayrı ayrı aç, kapat.
- **Kayıtlar:** her oyundan önce yedek alınır, tek tuşla geri dönülür.
- **Güncelleme:** yeni sürümü uygulamanın içinden kurar.

**Gerekenler:** Windows 11 24H2, NVIDIA RTX 30 ya da yenisi (AMD RX 7000 ve yenisi deneysel), 16 GB RAM, 30 GB boş disk, Visual C++ 2015-2022 (x64) ve oyunun sana ait kopyası (1.0.2.1). Yalnızca RTX 3060 Laptop ile denendi. AMD kartta ve HDR ekranda denenmedi.

**Shader'lar pakette yoktur.** Oyunun kendi dosyalarından, ekran kartına göre ilk açılışta bir kez hazırlanır. RTX 3060 Laptop'ta yaklaşık 25 dakika sürdü; sonraki açılışlarda beklenmez.

**Kurulum:** [Sürümler](../../releases/latest) sayfasından `Tornado-win64.zip` dosyasını indir, bir klasöre çıkar ve `Tornado.exe` dosyasını aç.

## English

![Tornado](docs/en/play.png)

| Settings | Frame generation |
|---|---|
| ![Settings](docs/en/settings.png) | ![Frame generation](docs/en/frame-generation.png) |
| **In-game menu (F10) and FPS (F9)** | **Mods** |
| ![In-game menu](docs/oyun-ici.png) | ![Mods](docs/en/mods.png) |
| **Preparing** | **Saves** |
| ![Preparing](docs/en/preparing.png) | ![Saves](docs/en/saves.png) |

DLSS, FSR and XeSS, frame generation (RTX 20 and 30 use MFG-Unlocker), HDR10. Tried on an RTX 3060 Laptop only: AMD cards (RX 7000 and newer) and HDR screens are supported in the code but not tried.

Shaders are not in the package: they are prepared once, on the first start, from your own copy of the game (about 25 minutes on an RTX 3060 Laptop).

Extract `Tornado-win64.zip` from the [latest release](../../releases/latest), open `Tornado.exe`, choose the game's folder and press Play. Needs Windows 11 24H2, an NVIDIA RTX 30 or newer, 16 GB of RAM, 30 GB of free disk, Visual C++ 2015-2022 (x64) and your own copy of the game (1.0.2.1). The language is under Hakkında / About.

## Derleme / Build

`src` ve `ui` launcher'dır: `cargo build --release` (Windows, Rust 1.98.1). Motor ayrı bir programdır; kaynağı her sürümdeki `-source.zip` içinde, `engine` klasöründedir.

## Lisans / License

GPL-3.0. Motor başkalarının açık kaynaklı çalışması üzerine kuruludur; yapımcıları ve değişiklikler [NOTICE.md](NOTICE.md) ve [CREDITS.md](CREDITS.md) dosyalarında yazar. Yazı tipi Sofia Sans (OFL). Oyun dosyası, mod ya da NVIDIA, AMD, Intel ve Microsoft dosyası içermez; gerekenler izinle yapımcılarından indirilir.
