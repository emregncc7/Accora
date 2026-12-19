<p align="center">
  <a href="README.md">English</a> &nbsp; · &nbsp; <strong>Türkçe</strong> &nbsp; · &nbsp; <a href="README.de.md">Deutsch</a> &nbsp; · &nbsp; <a href="README.es.md">Español</a> &nbsp; · &nbsp; <a href="README.fr.md">Français</a>
</p>

![Accora](docs/accora.svg)

<h1 align="center">Accora</h1>
<p align="center"><strong>Her proje için kullanacağın yapay zekâ hesabını seç.</strong></p>

Kişisel hesabını ve ekip hesaplarını aynı bilgisayarda yönet. Bir projeyi belirli bir hesaba bağlayabilir, kota durumuna göre otomatik seçim yapabilir veya kod incelemesinde bir Claude profilini yönetici olarak kullanabilirsin.

[İlk kullanım](#ilk-kullanım) · [Sağlayıcılar](#sağlayıcılar) · [Claude Desktop](#claude-desktop-ile-çalışma) · [Gizlilik](#kaynaklar-ve-veriler) · [Derleme](#geliştirme) · [Lisans](LICENSE)

## İlk kullanım

GitHub’daki **Releases** bölümünden `accora-0.2.0-windows-x64.zip` ile `SHA256SUMS.txt` dosyalarını indir. Aşağıdaki PowerShell çıktısını güvenilir bir kaynaktan aldığın doğrulama listesindeki Windows satırıyla karşılaştır.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

Windows x64 ve Microsoft Edge WebView2 Runtime gerekir. Windows arşivini açıp uygulamayı çalıştır. Uygulama imzalanmamıştır. Dağıtımda hesap bilgisi yoktur. Aynı Windows kullanıcısı altında açarsan daha önce kaydettiğin yerel ayarlar görünür.

1. `accora.exe` dosyasını aç. **12 profillik önizleme** ile örnek hesapları inceleyebilirsin. Bu modda kayıt ve sağlayıcı çağrıları kapalıdır.
2. Önizlemeden çık. **Profil ekle** ile sağlayıcıyı seç ve örneğin `sample-dev` adını ver. **Kaydet** yalnızca kaydı oluşturur. **Kaydet ve oturum aç** sağlayıcının kendi giriş aracını açar. Sunulan ekip ve çalışma alanlarını sağlayıcı belirler.
3. **Projeler → +** üzerinden bir klasör seç. Mevcut klasör yerinde kullanılır. Boş klasör seçeneği yeni bir alt klasör oluşturur. Git seçeneği HTTPS üzerinden tek dalın son sürümünü indirir.
4. **Genel Bakış** içinde `sample-dev` satırını aç, projeyi seç ve **Projeyi aç** düğmesine bas. Normal gönderim salt okunur. Yazma izni varsa **Dosyalara uygula** seçeneği de görünür. **Ayrı terminal** etkileşimli sağlayıcı aracını açar.
5. İstersen **Rol ekle** ile yönetici, geliştirici veya başka bir rol tanımla. Rolün sağlayıcısı, model kimliği ve hesabı değiştirilebilir. Sabit hesap doluysa başka hesaba geçilmez.

## Sağlayıcılar

| Sağlayıcı | Bu sürümdeki işlev |
| --- | --- |
| Codex | Ayrı profil klasörleri, giriş, elle kota yenileme, sohbet, terminal ve izinli yerel düzenleme |
| Claude Code | Ayrı profil klasörleri, giriş, kota sorgusu, sohbet, izinli düzenleme ve terminal. Kota bilgisi CLI sürümüne ve planın sunduğu verilere bağlıdır |
| Claude Desktop | Komut çalıştırabilen yerel oturumdan harici yönetim. Claude Code kurulumu bu kullanım için gerekli değildir |
| Gemini | Antigravity CLI ile tek yerel Google hesabı, kota sorgusu, otomatik seçim sohbet ve izinli düzenleme |
| DeepSeek | Windows `curl.exe` üzerinden isteğe bağlı ücretli API, oturumluk anahtar, bakiye, doğrudan metin soruları ve listelenen dosyalarda düzenleme |

Araç varlığı oturum durumunu göstermez. Accora mevcut hesapları içe aktarmaz, eksik araçları kurmaz ve sağlayıcılar arasında mesaj taşımaz. Sağlayıcı sürümleri arasındaki farklılıklar giriş, kota okuma ve oturum sürdürme işlevlerini etkileyebilir.

## Birden fazla hesabın kotası

Her Claude hesabını ayrı bir profil olarak ekle. Sağlayıcı penceresinde doğru hesap ve ekibi seç. Accora her CLI sürecine o profile ait `CLAUDE_CONFIG_DIR` ya da `CODEX_HOME` dizinini verir. Claude Desktop’ta açık hesabı değiştirmene gerek yok. Aynı üyeliği iki kez eklemek yeni bir kota oluşturmaz.

**Kaydet ve oturum aç** ile giriş başarıyla tamamlanınca bir sorgu yapılır. **Kaydet** tek başına yalnızca yerel kayıt oluşturur. **Kotaları yenile** filtrelerden bağımsız olarak tüm Codex, Claude ve Gemini profillerini sırayla sorgular. Tek bir profil için satıra tıklayıp ilgili kota düğmesini kullan. Dairesel ok yalnızca yerel veriyi yeniler.

Gemini için Google hesabıyla giriş yapılmış [Antigravity CLI](https://antigravity.google/docs/cli/commands/usage/) 1.5.22 veya üstü gerekir. Accora `agy usage --json` çıktısında Gemini grubunun kalan payını kullanılan yüzdeye çevirir. İki kota da güncelse ve korunan pay yeterliyse profil otomatik seçime katılabilir. Google oturumu yerel Antigravity CLI ile ortaktır. Başka yerde hesap değiştirirsen kotayı yenile. Accora'nın başlattığı `agy` süreçlerinde otomatik güncelleme kapalıdır. Görevler plan modunda başlar, komut çalıştırma, MCP, dosya yazma ve web araçları engellenir.

Codex için `account/rateLimits/read`, Claude Code için deneysel `get_usage` kontrol isteği kullanılır. Accora model mesajı göndermez ve oturum anahtarlarını okumaz. Claude sorgusunda araçlar kapalıdır. Telemetri ve hata raporlama ayrı ayrı kapatılır. Kuruluş ağ politikası sorguyu engelliyorsa değerler eksik kalabilir.

**Ölçüm** sütunu son başarılı ölçümün yerel saatini gösterir. Durum simgesinin üzerine gelerek açıklamayı görebilirsin. Başarısız sorguda önceki başarılı ölçüm varsa korunur ve profil otomatik seçimden çıkar. Yeni bir girişte eski üyeliğin oranları kullanılmaz. `—` bilinmeyen bir değerdir. **%0 · Başlamadı** ise sağlayıcının açıkça sıfır kullanım ve henüz belirlenmemiş sıfırlama zamanı bildirdiğini gösterir.

### Kota durumları ve DeepSeek

Yeşil son 15 dakikada ölçülen değeri, sarı eski ölçümü, kırmızı dolu kotayı veya sorgu hatasını, gri eksik veriyi belirtir. Genel bakış kullanılan yüzdeyi, ayrıntılar hem kullanılan hem kalan yüzdeyi gösterir. Geri sayım yereldir. İki ölçüm arasında başka uygulamalar kotayı tüketebilir. Görevden önce ilgili profillerin eski kotaları kontrol edilir. Otomatik rol kullanılabilir bir hesap bulduğunda arama durur.

DeepSeek profilini kaydet ve profil ayrıntılarında [API anahtarını](https://platform.deepseek.com/) gir. Bağlantı sadece bakiyeyi sorgular. Bağlantıyı kesince veya Accora kapanınca anahtar unutulur. Ücretsiz sohbet [API kullanım ücretlerini](https://api-docs.deepseek.com/quick_start/pricing/) karşılamaz. Profili doğrudan seçip ücretli isteği ayrıca onayla. Soru gönderirken yalnızca yazdığın mesaj gider. Geçmiş, otomatik rol veya harici komut desteği yoktur. Profil izinlerinde okuma ve yazma açıksa **Dosyalara uygula** ile hedef dosyaları listeleyebilirsin: yalnız bu dosyaların tam metni (en çok 256 KiB) API’ye gönderilir, yanıt Accora’nın JSON değişiklik denetiminden geçer, düzenleme yanıtı en çok 8.192 token olur. Varsayılan model `deepseek-flash`, diğer seçenek `deepseek-v4-pro`. Yanıt sınırı 1.024 token. Gerçek bakiyeli bir hesapla canlı test yapılmadı.

## Claude Desktop ile çalışma

**Ayarlar → Harici yönetici** altında yerel komutlara ve ilgili projeye ayrı ayrı izin ver. Kaydet. Claude Desktop’ta aynı proje klasörünü aç. **Komut örneği** gerçek EXE yolunu gösterir. Accora penceresi kapalıyken de PowerShell üzerinden şu komutlar çalışabilir.

```powershell
$accora = (Resolve-Path .\accora.exe).Path  # Uygulama klasöründe çalıştır, sonra proje klasörüne geç
& $accora profiles
& $accora usage
& $accora refresh 'Example reviewer'
& $accora quick 'Example lead' 'Yalnızca ACCORA_OK yaz.'
& $accora --text ask 'Example reviewer' '17 × 23' | Out-String
& $accora --text quick 'Example reviewer' 'Bu cümleyi İngilizceye çevir.' | Out-String
& $accora run sample-dev 'Tarih ayrıştırıcısını incele ve bulguları bildir.'
& $accora role 'Geliştirici' 'Testlerde eksik senaryoları bul.'
& $accora status
```

Komutlar JSON döndürür. Mesaj yerine `-` verilirse standart girdiden okunur. Çalışan görevi durdurmak için `stop` komutuna `status` çıktısındaki görev numarasını ver. Tek seferlik dış Codex çağrıları geçici oturum kullanır.

**Hızlı soru** ve `ask` Claude ve Gemini profillerinde iki tam sayının toplama, çıkarma, çarpma ve kalansız bölme işlemini yerelde çözer. Diğer sorular tek seferlik bir model isteğine dönüşür. Doğrudan model yanıtı istiyorsan `quick` kullan. Hızlı sorular önceki sohbeti sürdürmez. Gemini için Accora profilinin içinde ilk kullanımda tek bir kısa ajan tanımı oluşturulur. Proje klasörüne yazılmaz. Sağlayıcının kendi oturum kayıtları olabilir. Normal dosya incelemesi için `run` kullan.

**Ayarlar → Görünüm** altında Türkçe, İngilizce, Almanca, İspanyolca veya Fransızca arayüzü seçip kaydet. ASCII kedi animasyonunu aynı yerden kapatabilirsin. Pencere veya kedi görünmediğinde hareket durur. Sistem hareket azaltma tercihi önceliklidir.

**Terminal → Proje** menüsünde ana klasörün hemen altındaki Git depolarını otomatik aramaya ayrı ayrı dahil edebilirsin. Seçim yalnızca aday dosyaların bulunmasını etkiler. Harici komut, dosya düzenleme veya hesap izinleri değişmez.

## Büyük projelerde kod incelemesi

> Tarih ayrıştırıcısının 29 Şubat’ı nasıl işlediğini incele. Dosyaları değiştirmeden eksik testleri bildir.

Bu örnek için fonksiyonun yerini bilmen gerekmez. Otomatik kapsamda yönetici aday dosya ve sembol adlarını inceler. Çalışana seçilen kod parçaları gider. Her iki profilin tüketimi de sayılır.

**Hafif yönetici** isteğe bağlıdır. Projenin Terminal sekmesinde önce işi yapacak hesabı seç. Ardından “Yönetici yok” listesinden farklı bir Claude profili seç. Çalışan profil veya proje değiştiğinde yönetici seçimi sıfırlanır. Claude Desktop gerekmez.

```powershell
& $accora manage 'Example lead' 'Example reviewer' 'No tools. Calculate 17 times 23. Reply only with the integer.'
& $accora manage --project 'Example lead' 'Example reviewer' 'Yalnızca src/lib.rs içindeki parse fonksiyonunu incele.'
```

- **Yalnızca metin** modunda Claude görevin araçsız yapılabileceğine karar verirse Accora özgün mesajı seçilen Claude veya Gemini profiline aynen iletir. Her görev bağımsızdır. Yerel hesaplama kısayolu kullanılmaz.
- **Otomatik** seçimi, yöneticiyle yapılan Claude ve Gemini proje incelemelerinde varsayılandır. Terminalde yönetici seç, komut satırında `manage --project` kullan. Görevde kaynak yolu varsa arama o yollarla sınırlanır. Yol yoksa Accora klasör ve dosya adlarını görevdeki sözcüklerle eşleştirir. En fazla 12.000 girdi incelenir. Gizli klasörler, bağımlılıklar ve yaygın derleme çıktıları atlanır. Sürekli tarama veya kalıcı indeks yoktur.
- Yönetici görevle birlikte aday dosya ve simge adlarını alır. Kod bölümlerini numarayla seçer. Seçili satırlar yalnızca çalışana gider. Sonuçta `focus` alanı dosya ve satırları gösterir. Her aday dosyanın ilk 512 KiB bölümü taranır. Bir kod bölümü en fazla 180 satırdır. Uzun işlevler veya farklı adlandırmalar eksik sonuç verebilir. Gerektiğinde manuel aralık seç.
- **Ekonomik** (`--scope economy`) en fazla 4, **Otomatik** (`--scope auto`) 8, **Derin inceleme** (`--scope deep`) 14 bölüm seçtirir. **Manuel** modda aşağıdaki `--focus` seçeneğini kullan. Codex çalışanı standart salt okunur proje incelemesini kullanır.
- Yönetici dosya veya sohbet geçmişi almaz. 4096 baytı aşan mesajların yalnızca başını ve sonunu görür. Çalışan görev metninin tamamını alır. Her iki profil de kendi sağlayıcısına istek gönderir. Bir görevde en fazla bir yönetici ve bir çalışan çağrılır. Yanıt tekrar yöneticiye gönderilmez.
- JSON çıktısında `manager.tokens` yöneticiye, `tokens` çalışana aittir. `total_tokens` ikisinin toplamıdır. Gemini için önce sağlayıcının `total_tokens` değeri kullanılır. Bu alan yoksa giriş ve çıkış toplanır. Gemini önbellek okuma ve düşünme sayaçları ayrıca gösterilir, toplama ikinci kez eklenmez. Geçmiş kullanım kayıtları geriye dönük değiştirilmez.

**Görev ayarları** Terminal sekmesinde mesaj alanının altındadır. Komut satırında seçenekleri profil adlarından önce yaz.

```powershell
& $accora manage --project --effort low --budget 16000 --focus 'src/main.py:run,10-25' --focus 'tests/test_main.py:test_run' 'Example lead' 'Example reviewer' 'Tarih filtresini ve test kapsamını incele.'
```

- **Düşünme** Gemini modelinin desteklediği seviyelerden birini seçer. Seçim boşsa normal incelemede sağlayıcının varsayılanı, özel model belirtilmemiş araçsız görevlerde düşük seviye kullanılır.
- **Token bütçesi** boşsa sınır yoktur. Accora gönderim öncesinde metnin UTF-8 bayt sayısını ihtiyatlı bir ön kontrol olarak kullanır. Bu, gerçek token sayımından farklıdır ve bazı istekleri erken durdurabilir. Yönetici tüketimi kalan bütçeden düşülür. Gemini tamamlanan adımın kullanımını bildirdiğinde sınıra ulaşılırsa işlem durdurulur. Sağlayıcının tek adımı sınırı aşabilir. Ara sayaç bildirmeyen çağrılarda aşım sonuçta görünür.
- **Yalnızca seçili kod** Claude veya Gemini için her satıra bir göreli yol alır. Python üst düzey işlevleri ad ve girintiyle seçilir. Diğer kaynak dosyaları veya karmaşık tanımlar için orijinal satır aralıklarını kullan. Accora en fazla 8 dosyayı yerelde okur, seçilen kısımları satır numarasıyla çalışana gönderir. Dosya başına 8 MiB tarama, aralık başına 500 satır ve toplam 32 KiB alıntı sınırı vardır. Seçim bulunamazsa gönderim durur. Çalışan dosya araçlarını ve önceki oturumu kullanmaz. Alan boşsa normal proje incelemesi geçerlidir.

**Harici yönetici** basit soruları kendi çözebiliyorsa ikinci bir profil çağırmasına gerek yoktur. Bağımsız işler için yeni oturum aç. Gereken kısa soruyu tek sefer aktar. `--text` ile yalnızca yanıt döner. Token sayaçları Accora'da tutulur. Bu seçenek `run`, `role`, `quick`, `manage` ve `ask` için geçerlidir. Yönetici uygulamanın kendi geçmişi ve harcaması ayrı kalır.

**Fast** profil düzenleme ekranında isteğe bağlıdır ve başlangıçta kapalıdır. Desteklenen model ve planlarda Accora her görev için hızlı hizmet ister. Otomatik seçimdeki görevler ve ayrı terminaller de bu tercihi kullanır. [Codex Fast](https://learn.chatgpt.com/docs/agent-configuration/speed) kotayı daha hızlı tüketebilir. [Claude Fast](https://code.claude.com/docs/en/fast-mode) kullanım kredisi gerektirir ve ekip iznine bağlı olabilir. Hız modunun kabulü sağlayıcıya bağlıdır. Hızlı soru modu Fast seçeneğini açmaz.

### Profil bazlı dosya izinleri

**Profiller → Düzenle → Profil izinleri** bölümünde okuma, mevcut dosyaları düzenleme, yeni dosya oluşturma ve ayrı terminal açma izinlerini seç. Varsayılan olarak yalnızca okuma açıktır. Eski bir sürümden geçerken her profilin izinlerini gözden geçir. **Ayarlar → Dosya yazma** seçeneğini ilgili proje için de aç. CLI kullanımı ayrıca genel ve proje bazlı yerel komut izni gerektirir.

- Normal gönderim ve `run` proje dosyalarını değiştirmez. Açıkça seçtiğin Claude, Gemini veya Codex profiliyle tek görev için **Dosyalara uygula** düğmesini kullan. İsteğe bağlı hedef listesi yazmayı sınırlar. Boş bırakılırsa proje içindeki desteklenen dosyalar kapsam dahilindedir. Okuma kapsamı bu listeden bağımsızdır.
- CLI örnekleri: `& $accora edit --file src/app.ts sample-dev 'Başlıktaki yazım hatasını düzelt'` veya `& $accora manage --edit --file src/app.ts sample-lead sample-dev 'Başlıktaki yazım hatasını düzelt'`. Birden çok hedef için `--file` seçeneğini tekrarla. Yönetici yalnız yönlendirir. `profiles` çıktısındaki `access` profil ayarlarını, `can_write` geçerli proje iznini de hesaba katar. Başarıda `changed` yazılan yolları listeler.
- **Claude** profilleri dosyaları kendi Read, Edit ve (yeni dosya izni varsa) Write araçlarıyla düzenler. İzinler Claude'un kural listesiyle sınırlanır: hedef listesi veya proje klasörü, bağımlılık dosyaları (`package.json`, kilit dosyaları, `Cargo.toml` vb.), gizli dosyalar ve kayıtlı alt projeler hariç. Komut olarak yalnız **Ayarlar → Test komutu** alanına yazdığın tek komutu çalıştırabilir (ör. `node test.cjs`). Kurulum komutları bu alana kabul edilmez. Claude'un Edit aracı eksik dosyayı da oluşturabildiği için yeni dosya izni kapalıyken var olan hedefleri `--file` ile ver. Değişiklikler görev sırasında yazılır. Durdurulan veya bütçeyi aşan görevde yazılmış değişiklikler kalabilir, `changed` listesi bunları gösterir.
- **Gemini** profilleri hedef listesi verildiğinde dosyaları kendi araçlarıyla düzenler. Antigravity kuralları yalnız tam yol eşleştirdiği için yazma izni listedeki dosyalarla sınırlıdır; liste yoksa aşağıdaki JSON yolu kullanılır. Test komutu varsa yalnız o komut çalışır ve Windows kafesinde (`--sandbox`) ağsız çalışır. Diğer komutlar ve yazmalar başsız modda reddedilir.
- **Codex** için doğrudan yazma, projede **Geniş yetki** açık değilse kapalı kalır. Codex’in Windows kafesi ağı ve proje dışına yazmayı engeller, ama proje içinde dosya silmeyi ve bağımlılık dosyalarını değiştirmeyi engelleyen yol kuralı yoktur. Komut kuralları da PowerShell içindeki komutu görmez.
- Gemini (liste yoksa), Codex ve DeepSeek için Accora, sağlayıcıya kabuk veya doğrudan yazma aracı vermeden modelin ürettiği değişiklikleri uygular. Yalnız var olan klasörlerde desteklenen UTF-8 metin ve kod dosyaları, görev başına en çok 24 işlem ve dosya başına 2 MiB. Silme, üzerine yeni dosya oluşturma, gizli yollar ve bağlantılar desteklenmez. Eski metin tam bir kez eşleşmeli. Dosya izinleri kodun güvenliğini garanti etmez. Derlemeden önce farkı incele.
- Codex proje görevlerinde Accora ile gelen [yerel MCP aracı](https://developers.openai.com/codex/mcp/) dosya okur, klasör listeler ve metin arar. Her istekte profil iznini kontrol eder, ayrı kayıtlı alt projeleri atlar ve çıktı miktarını sınırlar. Ağ bağlantı noktası açmaz, ayrı kurulum gerektirmez. Büyük klasörlerde arama eksik kalabilir. Gerekirse daha dar bir klasör seç. Her araç çağrısı ek giriş ve önbellek tüketimi oluşturabilir.

**Claude Desktop** kendi komutlarını Accora’ya uğramadan çalıştırabilir. Yerel projede `.claude/settings.local.json` içindeki `permissions.ask` listesine `Bash` ve `PowerShell` ekle. Manuel modda, komutu inceledikten sonra yalnızca o çalıştırmaya izin ver. Proje kuralları diğer programları veya makinenin tamamını kapsamaz. Dosya değişiklikleri sonraki bir derlemenin bağımlılıklarını değiştirebilir.

Yerel komutlar çalışma klasörüne göre izin kontrolü yapar. Aynı Windows kullanıcısıyla çalışan başka programlar da izinli klasörden bu komutları çağırabilir. Bu özellik uygulama kimliği doğrulamaz. İç içe projelerde en derindeki kayıt geçerlidir.

Tek seferlik CLI görevlerinde ve oturumsuz düzenlemelerde Codex ve Claude daha kısa temel talimatlar kullanır. Bu, yanıt kalitesini etkileyebilir. Profil izinleri ve proje araçları aynı kalır. Codex, yolları bilinen dört dosyayı tek `read_file` çağrısında okuyabilir. Gemini, model veya çaba düzeyi seçilmemişse 4 KiB’a kadar tek bir dosyaya yönelik kısa ve doğrudan düzenlemelerde düşük çaba kullanır. Sağlayıcının standart ayarları için `& $accora edit --full-context --file src/app.ts sample-dev 'Başlığı düzelt'` komutunu kullanabilirsin. Normal proje sohbetleri ve ayrı terminaller mevcut ayarlarını korur.

## Yeni projeyi yerel komutla bağlama

**Ayarlar → Harici yönetici → Yerel komutlara izin ver** açıkken yeni projenin kökünde çalıştır. Komut başka bir klasör yolu kabul etmez. Sürücü kökünü veya mevcut bir projeyle iç içe geçen klasörü kaydetmez.

```powershell
& $accora project check --edit --create --profile 'Example dev'
& $accora project add --edit --create --profile 'Example dev'
& $accora profiles
```

`check` kayıt yapmaz. `add` için önceden verilmiş, aynı klasör, profil listesi ve izinlere ait tek kullanımlık onay varsa tüketilir. Aksi durumda Windows onay penceresi açılır. `--approved-only` ile pencere açmadan eksik onayda durur. Ön onay, yerel Accora veri dizinindeki `project-once.json` dosyasında en fazla 24 saat geçerli bir istek olarak tutulur. Kayıt yapıldığında proje izinleri sen değiştirene kadar sürer. Onay aynı Windows hesabındaki yerel işlemler arasında ortaktır. Bu komut belirli bir uygulamanın kimliğini doğrulamaz.

Varsayılan salt okunurdur. `--profile` tekrarlanabilir. Atlanırsa tüm projelere açık, okuma izinli Claude, Codex ve Gemini profilleri seçilir. `--edit` mevcut profilin düzenleme yetkisini gerektirir. `--create` sadece o proje için yeni dosya oluşturma izni verir. Kapsamı **Ayarlar → Harici yönetici → Profil izinleri** üzerinden değiştir. Bu projelerde ayrı terminal kapalıdır. Kaydı tekrarlamak mevcut izinleri genişletmez. Diğer yerel programların Accora dışındaki erişimleri bu ayarlarla yönetilmez.

## Ekip görevi ve tüketim raporu

Projede **Ekip görevi** sekmesini aç. Yönetici ve çalışanlar için proje okuma izni olan Claude, Codex veya Gemini profilleri kullan. Otomatik seçime katılan çalışanlar başta işaretlidir. **Tümünü seç** diğer uygun profilleri de dahil eder. Onay ekranında hesapları ve Fast işaretlerini kontrol et. Aynı istek ve gerekli önceki sonuçlar seçilen sağlayıcılara gider.

Yönetici tek çağrıda her çalışana bir görev verir. Accora en fazla 24 çalışanı bağımlılık sırasına ve eş zamanlı ajan ayarına göre gruplar. Başarısız göreve bağlı işler atlanır. Otomatik tekrar veya başka hesaba geçiş yoktur. Durduğunda tamamlanmış değişiklikler korunur. **Tamamlandı** görevin sonuç döndürdüğünü gösterir. Kodun doğruluğu ayrıca sınanmalıdır.

Varsayılan erişim salt okunurdur. **Dosyalara uygula** açıkken yönetici her yazılacak dosyayı tek bir çalışana atar. Profilde gerekli düzenleme veya oluşturma izni ve projede yazma izni olmalıdır. Yeni klasör, paket kurulumu ve terminal komutu desteklenmez. Geçersiz planlarda çalışanlar çağrılmaz.

```powershell
& $accora team --all 'Example lead' 'Hata yollarını ve eksik testleri inceleyin.'
& $accora team --edit --worker 'Example dev' --worker 'Example reviewer' 'Başlığı düzeltin ve sonucu inceleyin.'
& $accora report
& $accora stop-team 42
```

`--all`, otomatik seçim ayarından bağımsız olarak proje erişimi olan tüm desteklenen çalışanları açıkça seçer. `--budget N` kalan bütçeyi sıradaki grup içinde paylaştırır. Tek bir çağrı bütçeyi aşabilir. Tüketim bilinmiyorsa bütçeli çalışmada yeni grup başlamaz. `--full-context` standart sağlayıcı talimatlarını korur.

Rapor yönetici dahil bildirilen toplamları kullanır. Codex önbelleği girişten ayrılır. Gemini önbelleği ve düşünme tokenları toplamla örtüşebilir. Eksik ölçümler çizgiyle gösterilir. Araçların döndürdüğü dosya metni ve kaydedilen tam dosya boyutu bayt cinsindendir. Windows işlem grubu ölçümleri CPU süresini, en yüksek ayrılmış bellek miktarını ve borular dahil giriş/çıkışı gösterir. Fiziksel disk trafiği veya abonelik ücreti bu değerlerden hesaplanamaz.

Yerel geçmiş açıksa proje başına yalnızca son ekip raporunun sayaçları, kimlikleri ve durumları saklanır. Görevler, yollar ve yanıtlar yalnızca ilk sonuçta bulunur. Sağlayıcıların kendi kayıt ayarları ayrıdır.

## Görevler, proje hafızası ve denetim

Uzun işlerde yönetici (ör. Claude Desktop) işi görevlere böler. Görevler ve proje hafızası Accora’nın veritabanında tutulur; proje klasörüne tek bir dosya bile yazılmaz. `& $accora task guide` yönetici kurallarını gösterir.

- `task new --criterion "Testler geçer" --file src/a.js <başlık> <görev>` görevi kabul kriterleri ve yazacağı dosyalarla açar. Her görev 1–24 dosya ve 1–12 kriter alır.
- `task run <no> <profil>` görevi o profile verir. Çalışan görev metnini, kriterleri, önceki çalışanın bıraktığı yeri ve proje hafızasını alır. Görevin dosyaları görev kapanana kadar bu profilindir; başka profil o dosyalara yazamaz (`task release <no>` sahipliği bırakır).
- Çalışan kendi işini “bitti ve doğrulandı” diye kapatamaz. `task verify <no> <profil>` farklı bir profille denetler. Denetçi dosyaları okur; Claude ve Gemini denetçileri ayrıca yalnız projenin test komutunu, `git status` ve `git diff` komutlarını çalıştırabilir. Her kriter kanıtla geçerse görev `COMPLETED AND VERIFIED` olur ve kapanır.
- `task set <no> <durum> [kaldığı yer]` durumu etiketler, `task note [metin]` kısa proje hafızasını (en çok 150 satır) baştan yazar. Projenin **Görevler** sekmesi açık görevleri, son kapananları ve hafızayı gösterir.
- Kapanan görevlerden proje başına son 200’ü saklanır. Proje silinince görevleri ve hafızası da silinir.

### Geniş yetki

**Ayarlar → Harici yönetici** altında proje başına **Geniş yetki** açılabilir. Kapalıyken yukarıdaki dar kurallar geçerlidir. Açıkken:

- **Claude** her komutu çalıştırabilir, paket kurabilir ve bağımlılık dosyalarını değiştirebilir. Silme (`Remove-Item`, `del` vb.), `git commit/push/reset/clean/checkout/restore/rebase`, `wrangler` ve `vercel` komutları kural listesiyle reddedilir. Gizli dosyalar ve `.git` klasörü kapalı kalır.
- **Gemini** aynı komut yasaklarıyla her komutu çalıştırabilir; dosya yazımı yine listedeki dosyalarla sınırlıdır. Kurulum için ağ gerektiğinden kafes kullanılmaz.
- **Codex** kendi araçlarıyla yazar ve komut çalıştırır. Windows kafesi yazmayı proje klasörüyle sınırlar ve `.git` salt okunur kalır, ama PowerShell içindeki komutlar süzülemez: Codex proje içinde dosya silebilir. Bu ayarı yalnız sürüm kontrolündeki projelerde aç.
- Komut yasakları en iyi çabadır; yeni bir araç veya dolaylı bir yol bunları aşabilir. Değişiklikleri git farkından incele.

## Kaynaklar ve veriler

- Hesap seçimi için her iki kota penceresi de biliniyor, en çok 15 dakika önce ölçülmüş, süresi dolmamış ve ayrılan payın üzerinde olmalıdır. Otomatik seçime açık uygun hesaplar arasında önce haftalık sıfırlanmasına 6 saatten az kalanlar, sonra kısa kotası 30 dakika içinde yenilenecekler değerlendirilir. Aynı öncelikte daha fazla kullanılabilir payı olan hesap öne çıkar.
- Sayaçlar yalnızca Accora üzerinden tamamlanan yönetilen görevlerin bildirdiği tokenları gösterir. Giriş, çıkış, önbellek okuma ve yazma ayrı tutulur. `—` veri bulunmadığını belirtir. Başka uygulamalardaki harcamalar ve ayrı terminaller dahil değildir.
- Varsayılan sınır iki eş zamanlı görevdir. Aynı profilde iki yönetilen iş aynı anda çalışmaz. Yönetilen görevlerin süre sınırı 30 dakikadır. Ayrı terminalin izinleri ve kapanışı sağlayıcının kontrolündedir.
- Ayarlar, görev durumları ve günlük toplamlar `%LOCALAPPDATA%\Accora\accora.sqlite` içindedir. Mesajlar bu veritabanına yazılmaz. Sağlayıcı araçları profil dizinlerinde oturum bilgisi ve geçmiş tutabilir. Codex kimlik dosyalarını içerebilen `%LOCALAPPDATA%\Accora\profiles` dizinini paylaşma. Profili listeden kaldırmak bu dizini silmez.
- Accora uygulama telemetrisi, sürekli kota taraması, zamanlanmış görev veya başlangıç servisi eklemez. Giriş, kota sorgusu, model kullanımı ve Git indirme işlemleri ilgili dış hizmetlerle iletişim kurabilir. İstemler ve incelenen proje içerikleri seçilen sağlayıcıya gidebilir.

## Geliştirme

Windows x64, Rust stable MSVC, Microsoft C++ Build Tools, Windows SDK ve WebView2 gerekir. Rust bağımlılık sürümleri `Cargo.lock` ile sabitlenmiştir. Hazır araçlar ve önbellek ile proje kökünde çalıştır.

```powershell
.\build.cmd test
.\build.cmd release
```

Komutlar çevrimdışı çalışır. Gerekli bağımlılıklar yerel önbellekte yoksa derleme durur. Yeni bir ortamda bağımlılıkları indirmek istiyorsan önce `cargo fetch --locked --target x86_64-pc-windows-msvc` çalıştır. Varsayılan çıktı `target\release\accora.exe` dosyasıdır. `ACCORA_TOOLS` isteğe bağlı olarak taşınabilir bir Cargo ve Rustup kurulumunun kökünü belirtir.

Testlerde bellek içi SQLite, sahte veriler ve görünmeyen bir WebView2 penceresi kullanılır. Gerçek sağlayıcıya bağlanılmaz. Canlı oturumların ve kota yanıtlarının ayrıca doğrulanması gerekir.

Accora, [MIT lisansı](LICENSE) ile dağıtılır. Windows paketindeki üçüncü taraf bildirimlerini dağıtım sırasında koru.
