# Tornado

[![Views](https://hits.sh/github.com/yusi1995/tornado.svg?label=views%20%2F%20g%C3%B6r%C3%BCnt%C3%BClenme&color=ffcc22)](https://hits.sh/github.com/yusi1995/tornado/) ![Downloads](https://img.shields.io/github/downloads/yusi1995/tornado/total?label=downloads%20%2F%20indirme&color=ffcc22)

**[English](#english)** | **[Türkçe](#türkçe)**

Runs the game directly on Windows. There is no translation layer: the engine draws straight to the graphics card.

Oyunu Windows'ta doğrudan çalıştırır. Arada çeviri katmanı yoktur: motor, oyunun görüntüsünü doğrudan ekran kartına çizer.

## English

![Tornado](docs/en/play.png)

| Settings | Frame generation |
|---|---|
| ![Settings](docs/en/settings.png) | ![Frame generation](docs/en/frame-generation.png) |
| **In-game menu (F10) and FPS (F9)** | **Mods** |
| ![In-game menu](docs/oyun-ici.png) | ![Mods](docs/en/mods.png) |
| **Preparing** | **Saves** |
| ![Preparing](docs/en/preparing.png) | ![Saves](docs/en/saves.png) |

**Taken with the photo mode (F11):**

![A picture taken with photo mode](docs/fotograf.jpg)

- **Upscaling:** DLSS, FSR and XeSS, also switched in the game with F10.
- **Frame generation:** 2x, 3x, 4x, 6x. RTX 20 and 30 use MFG-Unlocker.
- **Photo mode (F11):** time stands still, the camera flies, and the picture is kept without the game's interface.
- **For this PC:** one button sets everything by your card and RAM.
- **Smart balance:** when FPS falls below your target, cars, people and view distance become less step by step, and come back when there is room.
- **Memory:** while RAM is short, what the game has not used for some minutes leaves it. On a PC with 16 GB the game went from 8.3 to 4.0 GB in under five minutes, with no loss of FPS. If the card's memory overflows, textures get coarser by themselves.
- **Performance page:** every game is measured by itself: FPS, slowest 1%, card memory, compared with the one before.
- **Profiles:** keep your settings by name, and share them as a code.
- **Ray tracing:** reflections, shadows and bounced light from Medium to Ultra. (No path tracing or Ray Reconstruction.)
- **DualSense:** trigger resistance, haptics and the touchpad.
- **Settings:** ready-made choices, and every setting explained.
- **Mods:** switch what is in the `mods` folder on and off one by one.
- **Saves:** copied before every game; go back to one with a click.
- **Updates:** new versions install from inside the app, and you can go back to an older one.
- **Languages:** English and Turkish.

**Needs:** Windows 11 24H2, NVIDIA RTX 30 or newer (AMD RX 7000 and newer is experimental), 16 GB of RAM, 30 GB of free disk, Visual C++ 2015-2022 (x64) and your own copy of the game (1.0.2.1). Tried on an RTX 3060 Laptop only; not tried on an AMD card or an HDR screen.

**Shaders are not in the package.** They are prepared once, on the first start, from your own copy of the game (about 25 minutes on an RTX 3060 Laptop).

**Install:** extract `Tornado-win64.zip` from the [latest release](../../releases/latest), open `Tornado.exe`, choose the game's folder and press Play. If the app opens in Turkish: **Hakkında → English**.

### Is it safe?

Don't take our word for it; all of this can be checked:

- **The source is open.** The launcher is in this repository, the engine in every release's `-source.zip`. Anyone can read it and build it.
- **Check your download.** In PowerShell, `Get-FileHash Tornado-win64.zip` must show the value in the release's `SHA256SUMS.txt`. If it does not, delete the file.
- **Scanned with 64 antivirus programs.** On 2 January 2027, 63 found nothing in 1.0.0's `Tornado-win64.zip`, among them Kaspersky, BitDefender, ESET and Malwarebytes. One, DeepInstinct, flagged it without naming a virus; we take it for a false alarm. [The full VirusTotal report](https://www.virustotal.com/gui/file/621198a83b3d29d292f44c0cc9ac73ad231859a19b08794f3ec28c4cd6ec209b); you can scan it again there yourself.
- **No administrator rights.** Tornado does not ask for them.
- **Where it connects:** GitHub (updates; FSR, XeSS, DLSS and MFG-Unlocker if you need them) and nuget.org (Microsoft's DirectX files). What it fetches is checked by SHA-256 before use. There is no sign-in, and the engine keeps the game itself off the network.

**Why Windows may warn:** the files carry no paid signature, so SmartScreen can say "unknown publisher". The engine also runs the game inside its own program, which some antivirus programs find suspicious. Mods and MFG-Unlocker are made by others and run their own code: use only those you trust.

Download Tornado only from [this page](../../releases/latest).

## Türkçe

![Tornado](docs/oyna.png)

| Ayarlar | Kare üretme |
|---|---|
| ![Ayarlar](docs/ayarlar.png) | ![Kare üretme](docs/kare-uretme.png) |
| **Oyun içi menü (F10) ve FPS (F9)** | **Modlar** |
| ![Oyun içi menü](docs/oyun-ici.png) | ![Modlar](docs/modlar.png) |
| **Hazırlanıyor** | **Kayıtlar** |
| ![Hazırlanıyor](docs/hazirlaniyor.png) | ![Kayıtlar](docs/kayitlar.png) |

**Fotoğraf moduyla (F11) çekildi:**

![Fotoğraf moduyla çekilmiş bir görüntü](docs/fotograf.jpg)

- **Hazırsa iner:** ana ekrandaki hortum, shader hazırlığı ilerledikçe yere iner.
- **Fotoğraf modu (F11):** zaman durur, kamera uçar, fotoğraf oyunun göstergeleri olmadan kaydedilir.
- **Bilgisayarıma göre:** tek tuşla her şeyi kartına ve RAM'ine göre ayarlar.
- **Akıllı denge:** FPS hedefinin altına düşünce araçları, yayaları ve görüş mesafesini adım adım azaltır, rahatlayınca geri getirir.
- **Bellek:** RAM azken, oyunun birkaç dakikadır kullanmadığı veriler RAM'den çıkar. 16 GB'lık bir bilgisayarda oyun beş dakikadan kısa sürede 8,3 GB'tan 4,0 GB'a indi, FPS düşmedi. Kart belleği taşarsa dokular kendiliğinden düşer.
- **Performans sayfası:** her oyun kendiliğinden ölçülür: FPS, en yavaş %1, kart belleği; bir önceki oyunla karşılaştırılır.
- **Profiller:** ayarlarını adıyla sakla, kod olarak paylaş.
- **Işın izleme:** yansımalar, gölgeler ve yansıyan ışık Orta'dan Ultra'ya. (Path Tracing ve Ray Reconstruction yok.)
- **DualSense:** tetik direnci, ayrıntılı titreşim ve dokunmatik yüzey.
- **Ayarlar:** hazır seçimler ve her biri Türkçe açıklanan ayarlar.
- **Büyütme:** DLSS, FSR ve XeSS. Oyun içinde F10 ile de değişir.
- **Kare üretme:** 2x, 3x, 4x, 6x. RTX 20 ve 30'da MFG-Unlocker ile çalışır.
- **Modlar:** `mods` klasöründekileri ayrı ayrı aç, kapat.
- **Kayıtlar:** her oyundan önce yedek alınır, tek tuşla geri dönülür.
- **Güncelleme:** yeni sürümü uygulamanın içinden kurar, istersen eskisine döner.
- **Diller:** Türkçe ve İngilizce.

**Gerekenler:** Windows 11 24H2, NVIDIA RTX 30 ya da yenisi (AMD RX 7000 ve yenisi deneysel), 16 GB RAM, 30 GB boş disk, Visual C++ 2015-2022 (x64) ve oyunun sana ait kopyası (1.0.2.1). Yalnızca RTX 3060 Laptop ile denendi. AMD kartta ve HDR ekranda denenmedi.

**Shader'lar pakette yoktur.** Oyunun kendi dosyalarından, ekran kartına göre ilk açılışta bir kez hazırlanır. RTX 3060 Laptop'ta yaklaşık 25 dakika sürdü; sonraki açılışlarda beklenmez.

**Kurulum:** [Sürümler](../../releases/latest) sayfasından `Tornado-win64.zip` dosyasını indir, bir klasöre çıkar ve `Tornado.exe` dosyasını aç.

### Güvenli mi?

Sözümüze güvenmen gerekmez, hepsini kendin kontrol edebilirsin:

- **Kaynak kodu açık.** Launcher bu depoda, motor her sürümün `-source.zip` dosyasında. İsteyen okuyabilir ve kendisi derleyebilir.
- **İndirdiğin dosyayı doğrula.** PowerShell'de `Get-FileHash Tornado-win64.zip` yaz; çıkan değer sürümdeki `SHA256SUMS.txt` ile aynı olmalı. Farklıysa dosyayı sil.
- **64 antivirüsle tarandı.** 2 Ocak 2027'de 1.0.0'ın `Tornado-win64.zip` dosyasında 63'ü hiçbir şey bulmadı; Kaspersky, BitDefender, ESET ve Malwarebytes bunların arasında. Biri, DeepInstinct, virüs adı vermeden işaretledi; yanlış alarm olduğunu düşünüyoruz. [VirusTotal raporunun tamamı](https://www.virustotal.com/gui/file/621198a83b3d29d292f44c0cc9ac73ad231859a19b08794f3ec28c4cd6ec209b); oradan kendin de yeniden taratabilirsin.
- **Yönetici izni istemez.**
- **Nereye bağlanır:** GitHub (güncelleme; gerekirse FSR, XeSS, DLSS ve MFG-Unlocker) ve nuget.org (Microsoft'un DirectX dosyaları). İndirdiklerini kullanmadan önce SHA-256 ile doğrular. Hesap açmanı istemez, motor oyunun kendisini de internete çıkarmaz.

**Windows neden uyarabilir:** Dosyalarda ücretli imza yok, bu yüzden SmartScreen "bilinmeyen yayımcı" diyebilir. Motor oyunu kendi programının içinde çalıştırır, bazı antivirüsler bunu şüpheli bulabilir. Modlar ve MFG-Unlocker başkalarınındır ve kendi kodlarını çalıştırır; yalnızca güvendiklerini kullan.

Tornado'yu yalnızca [bu sayfadan](../../releases/latest) indir.

## Build / Derleme

`src` and `ui` are the launcher: `cargo build --release` (Windows, Rust 1.98.1). The engine is a separate program; its source is in the `engine` folder of every release's `-source.zip`.

`src` ve `ui` launcher'dır: `cargo build --release` (Windows, Rust 1.98.1). Motor ayrı bir programdır; kaynağı her sürümdeki `-source.zip` içinde, `engine` klasöründedir.

## License / Lisans

GPL-3.0. The engine builds on the open-source work of others; they and the changes are named in [NOTICE.md](NOTICE.md) and [CREDITS.md](CREDITS.md). The typeface is Sofia Sans (OFL). No game files, mods, or NVIDIA, AMD, Intel or Microsoft files are included; what is needed is downloaded from its makers, with your permission.

GPL-3.0. Motor başkalarının açık kaynaklı çalışması üzerine kuruludur; yapımcıları ve değişiklikler [NOTICE.md](NOTICE.md) ve [CREDITS.md](CREDITS.md) dosyalarında yazar. Yazı tipi Sofia Sans (OFL). Oyun dosyası, mod ya da NVIDIA, AMD, Intel ve Microsoft dosyası içermez; gerekenler izinle yapımcılarından indirilir.
