# Tornado 2.3.0

**English** | [Türkçe](#türkçe)

A launcher that runs the console version of the game on Windows. Its interface is available in 15 languages, including English and Turkish, and follows your Windows language. Made by **yusi1995**.

**[Download](../../releases/latest)**

## New in 2.3.0
Under Settings > Graphics > Automatic performance:
- **RAM saver:** while RAM is short, idle background programs give memory back. No program is closed.
- **VRAM guard:** makes room while VRAM is full, and gives it back afterwards.
- **Smart density:** thins people and traffic while FPS stays low, and brings them back when it recovers.

## Screenshots

![Play](gorseller/en-1-play.png)

![Settings](gorseller/en-2-settings.png)

![Mods](gorseller/en-3-mods.png)

![System](gorseller/en-4-system.png)

## Requirements
- Windows 10 or 11 (64-bit) and a processor with AVX2
- An NVIDIA RTX graphics card with at least 8 GB of memory (AMD Radeon RX 6000 and later is experimental)
- **Your own copy** of the Xbox Series version of the game. Tornado does not include or provide game files.

## Installation
1. Download `Tornado-win64.zip` from the Releases page and extract it to a new folder.
2. Keep the folder as it is and do not move single files out of it.
3. Open `Tornado.exe` and choose your game folder.
4. The step "Bring your saves" copies your old saves and leaves the originals untouched.
5. The step "Prepare shaders" takes a long time on the first run.

Back up your saves first. This package contains no mods; you can add your own later.

## Recommended settings
**[Tornado-onerilen-ayarlar-6GB.json](ayarlar/Tornado-onerilen-ayarlar-6GB.json)** is a settings profile for cards with 6 GB of memory. It favours FPS over picture quality: DLSS ultra performance, lower textures, 40 FPS limit. Open the link, press "Download raw file", then import it in Tornado from the profile menu on the Settings page.

## Updates
Tornado looks for a new version when it starts. You can also check by hand with the version button at the bottom left. "Update & Restart" downloads the new version, verifies it with SHA-256 and installs it. Your settings, saves and mods are kept.

Versions 2.0.0 and 2.1.0 do not have this feature, so moving from them to 2.3.0 is done by hand.

If you use 2.0.0 or 2.1.0, close Tornado and copy the files of this version over the old folder. "Automatic performance" takes the place of the Performance tab from 2.1.0.

## File verification
The SHA-256 checksums are in `SHA256SUMS.txt` on the Releases page.

## Rights and license
Tornado's name, icon, launcher design and in-game panels: © 2026 **yusi1995**.

Licensed under [GPL-3.0](LICENSE), without warranty. The source code is `Tornado-2.3.0-source.zip` on the same Releases page. License notices: [NOTICE.txt](NOTICE.txt).

Grand Theft Auto belongs to Rockstar Games and Take-Two Interactive; Xbox belongs to Microsoft. This project is unofficial and is not affiliated with these companies.

---

# Türkçe

Konsol sürümünü Windows'ta çalıştıran oyun başlatıcısı. Arayüzü Türkçe dahil 15 dildedir ve Windows dilini izler. Yapan: **yusi1995**

**[İndir](../../releases/latest)**

## 2.3.0 ile gelenler
Ayarlar > Grafikler > Otomatik performans bölümünde:
- **RAM koruyucu:** RAM azaldığında boşta duran arka plan programlarının belleğini geri alır. Hiçbir programı kapatmaz.
- **VRAM koruyucu:** VRAM dolunca yer açar, rahatlayınca geri verir.
- **Akıllı yoğunluk:** FPS düşünce yaya ve trafiği azaltır, düzelince geri getirir.

## Uygulama görüntüleri

![Oyna](gorseller/1-oyna.png)

![Ayarlar](gorseller/2-ayarlar.png)

![Modlar](gorseller/3-modlar.png)

![Sistem](gorseller/4-sistem.png)

## Gerekenler
- Windows 10 veya 11 (64 bit), AVX2 destekli işlemci
- En az 8 GB belleği olan NVIDIA RTX ekran kartı (AMD Radeon RX 6000 ve sonrası deneysel)
- Oyunun Xbox Series sürümünün **sana ait kopyası**. Tornado oyun dosyası içermez ve sağlamaz.

## Kurulum
1. Releases sayfasından `Tornado-win64.zip` dosyasını indir ve yeni bir klasöre çıkar.
2. Klasörü olduğu gibi tut, içinden dosya ayırma.
3. `Tornado.exe` dosyasını aç ve oyun klasörünü seç.
4. "Kayıtlarınızı içe aktarın" adımı eski kayıtlarını kopyalar, eskisine dokunmaz.
5. "Shader'ları hazırla" ilk seferde uzun sürer.

Kayıtlarını önce yedekle. Bu pakette mod yoktur; kendi modlarını sonradan kurabilirsin.

## Önerilen ayarlar
**[Tornado-onerilen-ayarlar-6GB.json](ayarlar/Tornado-onerilen-ayarlar-6GB.json)**, 6 GB bellekli kartlar için bir ayar profilidir. Görüntü kalitesi yerine FPS'yi öne alır: DLSS ultra performans, düşük doku, 40 FPS sınırı. Bağlantıyı aç, "Download raw file" düğmesine bas, sonra Tornado'da Ayarlar sayfasındaki profil menüsünden içe aktar.

## Güncelleme
Tornado açılışta yeni sürüm var mı bakar. Sol alttaki sürüm düğmesinden elle de denetleyebilirsin. "Güncelle ve yeniden başlat" dersen yeni sürümü indirir, SHA-256 ile doğrular ve kurar. Ayarların, kayıtların ve modların kalır.

2.0.0 ve 2.1.0'da bu özellik yoktur; o sürümlerden 2.3.0'a elle geçilir.

2.0.0 veya 2.1.0 kullanıyorsan Tornado'yu kapat ve bu sürümün dosyalarını eski klasörün üstüne kopyala. 2.1.0'daki Performans sekmesinin yerini "Otomatik performans" bölümü aldı.

## Dosya doğrulama
SHA-256 özeti Releases sayfasındaki `SHA256SUMS.txt` dosyasındadır.

## Haklar ve lisans
Tornado'nun adı, simgesi, başlatıcı tasarımı ve oyun içi panelleri: © 2026 **yusi1995**.

[GPL-3.0](LICENSE) lisanslıdır ve garantisizdir. Kaynak kodu aynı Releases sayfasındaki `Tornado-2.3.0-source.zip` dosyasındadır. Lisans bildirimleri: [NOTICE.txt](NOTICE.txt).

Grand Theft Auto, Rockstar Games ve Take-Two Interactive'e; Xbox, Microsoft'a aittir. Bu proje resmî değildir ve bu şirketlerle bağlantısı yoktur.
