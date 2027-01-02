// The game's options Tornado offers: the key in settings.ini, its values and what it does, in Turkish and English.
// `own` ones are Tornado's, and are kept in tornado.json.
const yes = [['on', 'Açık', 'On'], ['off', 'Kapalı', 'Off']]
const same = list => list.map(v => [v, v, v])
const levels = [['default', 'Oyunun', 'The game’s'], ['medium', 'Orta', 'Medium'], ['high', 'Yüksek', 'High'], ['ultra', 'Ultra', 'Ultra']]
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
    o('vram_guard', ['Kart belleği koruyucu', 'Card memory guard'], ['Kart belleği taşarsa dokuları kendiliğinden bir iki kademe düşürür, yer açılınca geri getirir. Takılmaları azaltır.', 'If the card’s memory overflows, textures get a level or two coarser by themselves, and finer again when there is room. Less stutter.'], yes),
    o('console', ['Ayrıntı düzeyi', 'Detail level'], ['Oyunun kendi iki düzeyi. Yüksek olan çok daha fazla kart belleği ister; 10 GB’tan azında düşük kalsın.', 'The game’s own two levels. The high one wants far more card memory; stay low below 10 GB.'], [['series-s', 'Düşük', 'Low'], ['series-x', 'Yüksek', 'High']], { own: 'console' }),
  ] },
  { id: 'speed', name: ['Akıcılık', 'Smoothness'], options: [
    o('live_vsync', ['V-Sync', 'V-Sync'], ['Ekranla eşzamanlar. 144 Hz ekranda: yarım en çok 72, üçte bir en çok 48, dörtte bir en çok 36 FPS.', 'Keeps step with the screen. At 144 Hz: half is at most 72 FPS, a third 48, a quarter 36.'], [['off', 'Kapalı', 'Off'], ['on', 'Tam', 'Full'], ['half', 'Yarım', 'Half'], ['third', 'Üçte bir', 'Third'], ['quarter', 'Dörtte bir', 'Quarter']]),
    o('frame_rate', ['FPS sınırı', 'FPS limit'], ['Oyun bundan hızlı çalışmaz. Dizüstünde ısıyı ve sesi azaltır.', 'The game runs no faster than this. Less heat and noise on a laptop.'], [['auto', 'Ekranın', 'The screen’s'], ...same(['20', '30', '40', '45', '50', '60', '72', '90', '100', '120', '144', '165', '180', '240', '300'])]),
    o('smart_balance', ['Akıllı denge', 'Smart balance'], ['Oyunun kendisi bu FPS’in altına düşünce araçları, yayaları ve görüş mesafesini adım adım azaltır, rahatlayınca geri getirir. Aşağıda seçtiklerin üst sınırdır.', 'When the game itself falls below this FPS, cars, people and view distance become less step by step, and come back when there is room. Your choices below are the most there is.'], [['off', 'Kapalı', 'Off'], ...same(['30', '40', '50', '60'])]),
    o('traffic_density', ['Trafik', 'Traffic'], ['Yoldaki ve park etmiş araçlar. Şehirde işlemciyi en çok bu rahatlatır.', 'Cars on the road and parked. In the city this helps the processor the most.'], same(percent.map(n => n + '%'))),
    o('crowd_density', ['Yayalar', 'People'], ['Kaldırımdaki insanlar.', 'People on the pavement.'], same(percent.map(n => n + '%'))),
    o('draw_scale', ['Görüş mesafesi', 'View distance'], ['Uzaktaki ağaç, çim ve nesneler nereye kadar çizilsin.', 'How far away trees, grass and things are drawn.'], same([30, 40, 50, 60, 70, 80, 100, 125, 150].map(n => n + '%'))),
    o('frame_generation', ['Kare üretme', 'Frame generation'], ['Oyunun kareleri arasına yeni kareler ekler: görüntü akıcılaşır, tuşlar biraz geç yanıt verir ve kart belleği harcar. RTX 20 ve 30’da MFG-Unlocker ile çalışır. V-Sync bu sırada kapalıdır.', 'Adds frames between the game’s: smoother to look at, a little slower to answer, and it takes card memory. RTX 20 and 30 use MFG-Unlocker. V-Sync is off meanwhile.'], [['off', 'Kapalı', 'Off'], ...same(['2x', '3x', '4x', '6x'])], { nvidia: true }),
    o('reflex', ['Reflex', 'Reflex'], ['Tuşa basmanla ekranda görmen arasındaki gecikmeyi kısaltır.', 'Less delay between pressing a key and seeing it.'], [['off', 'Kapalı', 'Off'], ['on', 'Açık', 'On'], ['boost', 'Güçlü', 'Boost']], { nvidia: true }),
    o('idle_memory', ['Kullanılmayanı RAM’den çıkar', 'Forget unused memory'], ['RAM azken, oyunun birkaç dakikadır dokunmadığı verileri yavaş yavaş RAM’den çıkarır. Gerekince geri gelir. RAM boşsa hiçbir şey yapmaz.', 'While RAM is short, what the game has not touched for some minutes leaves it little by little. It comes back when needed. With enough RAM nothing is done.'], yes),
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
  { id: 'rays', name: ['Işın izleme', 'Ray tracing'], options: [
    o('reflection_quality', ['Yansımalar', 'Reflections'], ['Su, cam ve ıslak yol. Ultra, oyunun hiçbir konsolda kullanmadığı düzeydir.', 'Water, glass and wet roads. Ultra is a level no console uses.'], levels),
    o('rt_directional_shadows', ['Güneş gölgeleri', 'Sun shadows'], ['Güneşin gölgeleri ışın izlemeyle çizilir: daha doğru kenarlar, daha az FPS.', 'The sun’s shadows are ray traced: truer edges, less FPS.'], levels),
    o('rt_local_shadows', ['Lamba gölgeleri', 'Lamp shadows'], ['Sokak lambaları ve farlar da ışın izlemeyle gölge yapar. Gece belli olur.', 'Street lamps and headlights cast ray-traced shadows too. Seen at night.'], levels),
    o('global_illumination_quality', ['Yansıyan ışık', 'Bounced light'], ['Yüzeylerden seken ışık. Path Tracing değildir, oyunun kendi yöntemidir.', 'Light that bounces off surfaces. This is not path tracing but the game’s own way.'], levels),
    o('volumetrics_quality', ['Sis ve ışık huzmeleri', 'Fog and light shafts'], ['Sisin ve ışık huzmelerinin ayrıntısı.', 'How fine fog and light shafts are.'], levels),
  ] },
  { id: 'pad', name: ['DualSense', 'DualSense'], options: [
    o('pad_triggers', ['Tetik direnci', 'Trigger resistance'], ['L2 ve R2, silaha ve frene göre direnir. Kol takılınca kendiliğinden çalışır.', 'L2 and R2 resist as weapons and brakes do. Works by itself once the pad is there.'], [['off', 'Kapalı', 'Off'], ['weak', 'Hafif', 'Light'], ['medium', 'Orta', 'Medium'], ['strong', 'Güçlü', 'Strong']], { own: 'pad_triggers' }),
    o('pad_haptics', ['Ayrıntılı titreşim', 'Haptics'], ['Yolu, motoru ve silahı elinde hissettirir. Kol kabloyla bağlı olmalı.', 'You feel road, engine and weapon in your hands. The pad has to be on a cable.'], [[true, 'Açık', 'On'], [false, 'Kapalı', 'Off']], { own: 'pad_haptics' }),
    o('pad_touch', ['Dokunmatik yüzey', 'Touchpad'], ['Kaydırmak yön tuşu olur. İkiye böl: sağ yarıya basmak menüyü, sol yarıya basmak haritayı açar.', 'A swipe is the D-pad. Split: a press on the right half is the menu, on the left half the map.'], [['off', 'Kapalı', 'Off'], ['on', 'Açık', 'On'], ['split', 'İkiye böl', 'Split']], { own: 'pad_touch' }),
  ] },
  { id: 'view', name: ['Ekran ve kamera', 'Screen and camera'], options: [
    o('display_mode', ['Pencere', 'Window'], ['Tam ekranda Alt+Tab da hızlıdır.', 'Alt+Tab is quick in full screen too.'], [['borderless', 'Tam ekran', 'Full screen'], ['windowed', 'Pencerede', 'Windowed']]),
    o('photo_mode', ['Fotoğraf modu', 'Photo mode'], ['Oyunda F11’e bas: zaman durur, kamera uçar, Enter fotoğraf çeker. Bir mod bozulursa bunu kapat.', 'Press F11 in the game: time stands still, the camera flies, Enter takes the picture. Turn it off if a mod breaks.'], [[true, 'Açık', 'On'], [false, 'Kapalı', 'Off']], { own: 'photo_mode' }),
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

/** What suits this PC: by the card's memory, its kind and the RAM. */
export function suited({ card, card_memory, memory, nvidia }) {
  const room = card_memory / 2 ** 30, ram = memory / 2 ** 30
  const model = Number(/RTX (\d{4})/.exec(card)?.[1] ?? 0), newer = model >= 4000
  const level = room < 7.5 ? 0 : room < 11.5 ? 1 : 2
  // (Of 16 GB the game leaves little: fewer cars and people help there too.)
  const tight = ram < 20
  const values = {
    upscaler: nvidia ? 'dlss' : 'fsr',
    upscaler_mode: ['balanced', 'balanced', 'quality'][level],
    texture_detail: room < 5 ? '1 level down' : 'full',
    vram_guard: level < 2 ? 'on' : 'off',
    idle_memory: tight ? 'on' : 'off',
    smart_balance: level < 2 ? (level ? '40' : '30') : 'off',
    console: level === 2 && !tight ? 'series-x' : 'series-s',
    traffic_density: tight ? '50%' : ['65%', '85%', '100%'][level],
    crowd_density: tight ? '40%' : ['65%', '85%', '100%'][level],
    draw_scale: ['50%', '80%', '100%'][level],
    live_vsync: 'off', motion_blur: 'off', depth_of_field: 'off', ram_saver: tight,
  }
  return nvidia ? { ...values, upscaler_preset: newer ? 'm' : 'k', reflex: 'on' } : values
}
