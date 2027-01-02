// The game's options Tornado offers: the key in settings.ini, its values and what it does, in Turkish and English.
// `own` ones are Tornado's, and are kept in tornado.json.
const yes = [['on', 'Açık', 'On'], ['off', 'Kapalı', 'Off']]
const same = list => list.map(v => [v, v, v])
const percent = [25, 40, 50, 65, 75, 85, 100, 125, 150]
const o = (key, name, about, values, more = {}) => ({ key, name, about, values, ...more })

export const groups = [
  { id: 'picture', name: ['Görüntü', 'Picture'], options: [
    o('resolution', ['Çözünürlük', 'Resolution'], ['Ekrana verilen görüntünün boyutu. Kart zorlanıyorsa 1920x1080 iyi bir seçimdir.', 'The size of the picture on your screen. 1920x1080 is a good choice for a card that struggles.'], [['auto', 'Ekranın', 'The screen’s'], ...same(['1280x720', '1920x1080', '2560x1440', '3840x2160'])], { own: 'resolution' }),
    o('upscaler', ['Büyütme', 'Upscaling'], ['Oyunu küçük çizip büyütür: daha çok FPS, daha az kart belleği. DLSS NVIDIA içindir ve en temizidir. FSR (AMD) ile XeSS (Intel) her kartta çalışır.', 'Draws the game smaller and enlarges it: more FPS, less of the card’s memory. DLSS is for NVIDIA, and the cleanest. FSR (AMD) and XeSS (Intel) work on every card.'], [['dlss', 'DLSS', 'DLSS'], ['fsr', 'FSR', 'FSR'], ['xess', 'XeSS', 'XeSS'], ['off', 'Kapalı', 'Off']]),
    o('upscaler_mode', ['Büyütme kalitesi', 'Upscaling quality'], ['Soldakiler daha net, sağdakiler daha hızlı.', 'Sharper to the left, faster to the right.'], [['native', 'Tam boy', 'Native'], ['quality', 'Kalite', 'Quality'], ['balanced', 'Dengeli', 'Balanced'], ['performance', 'Performans', 'Performance'], ['ultra performance', 'Ultra', 'Ultra']]),
    o('upscaler_preset', ['DLSS modeli', 'DLSS model'], ['RTX 20 ve 30 için K hızlı olandır. L ve M, RTX 40 ve 50 içindir.', 'K is the fast one on RTX 20 and 30. L and M are for RTX 40 and 50.'], [['k', 'K', 'K'], ['l', 'L', 'L'], ['m', 'M', 'M'], ['j', 'J', 'J']], { nvidia: true }),
    o('hdr', ['HDR', 'HDR'], ['HDR ekran içindir. Önce Windows ekran ayarlarında HDR’yi aç. Ekran HDR değilse hiçbir şey değişmez.', 'For an HDR screen. Turn on HDR in Windows’ display settings first. Without such a screen nothing changes.'], yes),
    o('texture_detail', ['Doku ayrıntısı', 'Texture detail'], ['Yalnızca kart belleği doluyorsa düşür. Dolmuyorsa FPS kazandırmaz.', 'Lower it only if the card’s memory fills up. Otherwise it gains nothing.'], [['full', 'Tam', 'Full'], ['1 level down', 'Bir kademe az', 'One less'], ['2 levels down', 'İki kademe az', 'Two less']]),
    o('console', ['Ayrıntı düzeyi', 'Detail level'], ['Oyunun kendi iki düzeyi. Yüksek olan çok daha fazla kart belleği ister; 10 GB’tan azında düşük kalsın.', 'The game’s own two levels. The high one wants far more card memory; stay low below 10 GB.'], [['series-s', 'Düşük', 'Low'], ['series-x', 'Yüksek', 'High']], { own: 'console' }),
  ] },
  { id: 'speed', name: ['Akıcılık', 'Smoothness'], options: [
    o('live_vsync', ['V-Sync', 'V-Sync'], ['Ekranla eşzamanlar. 144 Hz ekranda: yarım en çok 72, üçte bir en çok 48, dörtte bir en çok 36 FPS.', 'Keeps step with the screen. At 144 Hz: half is at most 72 FPS, a third 48, a quarter 36.'], [['off', 'Kapalı', 'Off'], ['on', 'Tam', 'Full'], ['half', 'Yarım', 'Half'], ['third', 'Üçte bir', 'Third'], ['quarter', 'Dörtte bir', 'Quarter']]),
    o('frame_rate', ['FPS sınırı', 'FPS limit'], ['Oyun bundan hızlı çalışmaz. Dizüstünde ısıyı ve sesi azaltır.', 'The game runs no faster than this. Less heat and noise on a laptop.'], [['auto', 'Ekranın', 'The screen’s'], ...same(['30', '40', '60', '90', '120', '144'])]),
    o('traffic_density', ['Trafik', 'Traffic'], ['Yoldaki ve park etmiş araçlar. Şehirde işlemciyi en çok bu rahatlatır.', 'Cars on the road and parked. In the city this helps the processor the most.'], same(percent.map(n => n + '%'))),
    o('crowd_density', ['Yayalar', 'People'], ['Kaldırımdaki insanlar.', 'People on the pavement.'], same(percent.map(n => n + '%'))),
    o('draw_scale', ['Görüş mesafesi', 'View distance'], ['Uzaktaki ağaç, çim ve nesneler nereye kadar çizilsin.', 'How far away trees, grass and things are drawn.'], same([30, 40, 50, 60, 70, 80, 100, 125, 150].map(n => n + '%'))),
    o('frame_generation', ['Kare üretme', 'Frame generation'], ['Oyunun kareleri arasına yeni kareler ekler: görüntü akıcılaşır, tuşlar biraz geç yanıt verir ve kart belleği harcar. RTX 20 ve 30’da MFG-Unlocker ile çalışır. V-Sync bu sırada kapalıdır.', 'Adds frames between the game’s: smoother to look at, a little slower to answer, and it takes card memory. RTX 20 and 30 use MFG-Unlocker. V-Sync is off meanwhile.'], [['off', 'Kapalı', 'Off'], ...same(['2x', '3x', '4x', '6x'])], { nvidia: true }),
    o('reflex', ['Reflex', 'Reflex'], ['Tuşa basmanla ekranda görmen arasındaki gecikmeyi kısaltır.', 'Less delay between pressing a key and seeing it.'], [['off', 'Kapalı', 'Off'], ['on', 'Açık', 'On'], ['boost', 'Güçlü', 'Boost']], { nvidia: true }),
    o('ram_saver', ['RAM koruyucu', 'RAM saver'], ['RAM azalınca boşta duran programların belleğini geri alır. Hiçbir programı kapatmaz.', 'Takes memory back from idle programs when RAM runs short. It closes none of them.'], [[true, 'Açık', 'On'], [false, 'Kapalı', 'Off']], { own: 'ram_saver' }),
  ] },
  { id: 'effects', name: ['Efektler', 'Effects'], options: [
    o('motion_blur', ['Hareket bulanıklığı', 'Motion blur'], ['Hızlı giderken görüntüyü bulanıklaştırır.', 'Blurs the picture when things move fast.'], yes),
    o('depth_of_field', ['Alan derinliği', 'Depth of field'], ['Odakta olmayan yerleri bulanıklaştırır.', 'Blurs what is out of focus.'], yes),
    o('vignette', ['Kararan köşeler', 'Dark corners'], ['Filmlerdeki gibi köşeleri koyulaştırır.', 'Darkens the corners, as in films.'], yes),
    o('aim_vignette', ['Nişan ve hız kararması', 'Aim and speed shade'], ['Nişan alırken ve hız yaparken kenarlar kararır.', 'The edges darken when you aim or drive fast.'], yes),
    o('heat_haze', ['Sıcak hava titremesi', 'Heat haze'], ['Asfaltın üstünde titreyen hava.', 'Air that shimmers over the road.'], yes),
    o('rain_fix', ['Yağmur düzeltmesi', 'Rain fix'], ['Yağmur damlalarının eksik kalmasını önler.', 'Keeps raindrops from going missing.'], [[true, 'Açık', 'On'], [false, 'Kapalı', 'Off']], { own: 'rain_fix' }),
  ] },
  { id: 'view', name: ['Ekran ve kamera', 'Screen and camera'], options: [
    o('display_mode', ['Pencere', 'Window'], ['Tam ekranda Alt+Tab da hızlıdır.', 'Alt+Tab is quick in full screen too.'], [['borderless', 'Tam ekran', 'Full screen'], ['windowed', 'Pencerede', 'Windowed']]),
    o('first_person', ['Birinci şahıs', 'First person'], ['Oyunu karakterin gözünden göster.', 'See the game through the character’s eyes.'], yes),
    o('gamma', ['Parlaklık', 'Brightness'], ['15 oyunun kendi değeridir.', '15 is the game’s own.'], same(['9', '11', '13', '15', '17', '19', '21'])),
  ] },
]

/** Ready-made choices. What they do not name stays. */
export const quick = [
  ['quickFps', { upscaler: 'dlss', upscaler_mode: 'performance', texture_detail: 'full', traffic_density: '40%', crowd_density: '40%', draw_scale: '40%', live_vsync: 'off', motion_blur: 'off', depth_of_field: 'off' }],
  ['quickMid', { upscaler: 'dlss', upscaler_mode: 'balanced', texture_detail: 'full', traffic_density: '50%', crowd_density: '40%', draw_scale: '40%', live_vsync: 'third', motion_blur: 'off' }],
  ['quickLook', { upscaler: 'dlss', upscaler_mode: 'quality', texture_detail: 'full', traffic_density: '100%', crowd_density: '100%', draw_scale: '100%', live_vsync: 'third' }],
]
