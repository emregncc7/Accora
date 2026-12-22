<p align="right">
  <a href="README.md">EN</a> · <strong>TR</strong><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

<p align="center"><strong>Yapay zekâ asistanınıza hedefi söyleyin. İşe uygun hesapları Accora seçsin.</strong></p>

Tek bir Windows masaüstü uygulaması ve komut satırı aracıyla birden fazla Codex, Claude ve Gemini hesabını, ayrıca yerel LM Studio modellerini kullanın. Accora her projenin erişim ayarlarını bilgisayarınızda tutar. Bir role sabit bir hesap atayabilir veya seçimi kalan kotaya göre Accora’ya bırakabilirsiniz.

[Başlangıç](#başlangıç) · [Sağlayıcı araçları](#sağlayıcı-araçları) · [Kaynaktan derleme](#kaynaktan-derleme)

## Nasıl çalışır?

![Hedef, planlama ve her adımdan sonra test](docs/readme-flow.svg)

1. **Hedefi iletin.** Projenin başlangıç metnini Codex, Claude Desktop veya Antigravity’ye yapıştırın. Asistanınız `accora do` ile yalnızca hedefi gönderir.
2. **İşi planlayın.** Accora’nın planlayıcısı işin nasıl bölüneceğine karar verir, kotaya göre hesap ve model seçer, büyük işleri sırayla yürütülecek küçük adımlara ayırır.
3. **Her adımı denetleyin.** Accora her adımdan sonra proje testini çalıştırır. 10 dakika boyunca dosyaya yazmayan adımı durdurur. İşe başlamadan önce de başarısız olan bir testi düzeltmeye çalışmaz.

## Performans karşılaştırması

**%60 daha az tokenla 12 gizli testin tamamı geçti.** Accora’da tek bir Codex çalışanı 422 bin, tek başına Codex Desktop ise 1,05 milyon token kullandı. Tek çalışanın kod inceleme puanı biraz daha düşüktü (38/60 ve 44/60).

Her yapılandırmayı aynı bilgisayarda (Ryzen 5 5600, 16 GB RAM) bir kez denedik. Görev, tarayıcıda çalışan küçük bir çiftlik oyununu geliştirmekti. Sonuçlar yalnızca bu görevi yansıtıyor.

Bu tokenların çoğu önbellekten okunur: ajan her adımda sohbetin tamamını yeniden gönderir. Önbellek hariç tek çalışan 48 bin, Codex Desktop 73 bin yeni token kullandı. Codex Desktop’ın otomatik güvenlik denetimi (963 ve 773 bin token) tabloya dahil değildir. En pahalı koşu ikisinin birlikte çalıştığı koşuydu, çünkü Desktop ajanı beklerken 30–60 saniyede bir yoklama yaptı. Artık `accora do` tek bir kısa sonuç döndürür, başlangıç metni de ajana yoklamak yerine beklemesini söyler.

![Her denemenin token tüketimi, süresi ve inceleme puanı](docs/readme-bench.svg)

| Deneme | Süre | Token | Gizli testler | Kod incelemesi |
| --- | ---: | ---: | ---: | ---: |
| Accora, tek Codex çalışanı | 3,1 dk | 422 bin | 12/12 | 38/60 |
| Accora, otomatik ekip | 6,1 dk | 668 bin | 12/12 | 43/60 |
| Yalnızca Codex Desktop | 5,9 dk | 1,05 milyon | 12/12 | 44/60 |
| Codex Desktop + Accora | 9,5 dk | 2,61 milyon | 12/12 | 44/60 |

### Aynı oyunda iki ek görev

Token sayıları bin cinsindendir. İnceleme sütunu, Codex Desktop’ın ayrı inceleme oturumunu gösterir.

| Görev | Codex Desktop | İnceleme | Accora çalışanları | Süre | Geçen test |
| --- | ---: | ---: | ---: | ---: | ---: |
| Yıldız ve kayıt hatalarının giderilmesi | 492 | 237 | 565 | 5 dk | 96 |
| Sürüm 3 (10 bölüm, ses, görseller) | 2.583 | 1.731 | 2.263 | 24 dk | 117 |

## Kaynak kullanımı

![Boştaki masaüstü uygulamasının ve ayrı bir komut satırı çağrısının bellek kullanımı](docs/readme-resources.svg)

Pencere açıkken ve uygulama boştayken Microsoft Edge WebView2 dâhil 7 işlem toplam **177 MB civarında özel bellek** kullandı (çalışma kümesi yaklaşık 330 MB). Bunun yaklaşık 5–9 MB’ı Accora’nın kendi işlemine aitti. Ayrı bir komut satırı çağrısı yaklaşık 9 MB kullandı.

Accora hizmet kurmaz, zamanlanmış görev oluşturmaz ve telemetri göndermez. Pencereyi ve komut satırı aracını kapattığınızda çalışan Accora işlemi kalmaz. Veritabanı yerel bir SQLite dosyasında tutulur. Uygulama boştayken ağ bağlantısı gerekmez.

## Başlangıç

**Releases** bölümünden `accora-0.2.0-windows-x64.zip` ve `SHA256SUMS.txt` dosyalarını indirin. Çalıştırılabilir dosya imzasızdır. Arşivi açmadan önce PowerShell çıktısını sağlama toplamı dosyasının güvenilir bir kopyasındaki Windows ZIP değeriyle karşılaştırın.

```powershell
Get-FileHash .\accora-0.2.0-windows-x64.zip -Algorithm SHA256
```

1. Microsoft Edge WebView2 Runtime yüklü bir Windows x64 sisteminde ZIP dosyasını açıp `accora.exe` uygulamasını çalıştırın. Node.js gerekmez.
2. Uygulama Türkçe açılır. **Ayarlar → Dil / Language** bölümünde English, Deutsch, Español, Français veya Türkçe seçeneklerinden birini seçip **Kaydet**’e basın. Bazı komut satırı, sistem ve sağlayıcı iletileri özgün dilinde kalır.
3. Önizlemede sağlayıcıya bağlanmadan 12 örnek profili deneyin. Önizlemeden çıkıp yeni profil ekleyin, sağlayıcıyı seçin ve benzersiz bir ad girin. Profili kaydedebilir veya kaydedip sağlayıcının oturum açma ekranına geçebilirsiniz.
4. **Projeler → +** üzerinden mevcut bir klasörü seçin, boş bir alt klasör oluşturun veya bir Git deposunun son sürümünü HTTPS üzerinden klonlayın. Projeyi açıp bir profil seçin. Rol ve yönetici atamak isteğe bağlıdır.

## Sağlayıcı araçları

Gereken araçları kendiniz kurun, `PATH` değişkenine ekleyin ve Accora’yı yeniden açın. Kullanılabilen hesapları, ekipleri, modelleri ve kotaları sağlayıcı belirler.

| Sağlayıcı | Araç | Destek |
| --- | --- | --- |
| Codex | `codex.exe` | Profiller, kota kontrolü, inceleme ve izinle düzenleme |
| Claude | Claude Code CLI (`claude.exe`) | Aynı özellikler ve isteğe bağlı yönetici rolü |
| Gemini | Antigravity CLI (`agy.exe`) | Tek ortak yerel Google oturumu, kota kontrolü, inceleme ve izinle düzenleme |
| DeepSeek | Windows `curl.exe` | Ücretli API, bakiye, doğrudan sorular ve listedeki dosyaları düzenleme |
| Git | `git.exe` | İsteğe bağlı klonlama |

**Kotalar.** Oturum açtıktan sonra kotaları yenileyin. Otomatik seçim için hem 5 saatlik hem haftalık ölçüm güncel olmalıdır. Sabit atanan hesap değişmez. Genel bakış kullanılan oranı gösterir. Yeşil son 15 dakikada ölçüm yapıldığını, sarı ölçümün eskidiğini, kırmızı kotanın dolduğunu veya kontrolün başarısız olduğunu, gri ise veri olmadığını belirtir. Diğer uygulamalar iki kontrol arasında kota tüketebilir.

**Token sayımı.** Sayaçlar yalnızca Accora’nın yönettiği ve kullanım verisi bildiren çağrıları kapsar. Bağımsız terminaller ve harici uygulamalar kapsam dışıdır. Hızlı mod tüketimi artırabilir. Bir adım, kullanım bildirilmeden önce bütçeyi aşabilir.

**DeepSeek.** Kaydedilmiş profile bir [API anahtarı](https://platform.deepseek.com/) girin. Bağlantı kurulurken bakiye kontrol edilir. Bağlantıyı kestiğinizde veya uygulamadan çıktığınızda anahtar silinir. Ücretsiz sohbet uygulaması [API ücretlerini](https://api-docs.deepseek.com/quick_start/pricing/) karşılamaz. Profili doğrudan seçin ve her ücretli mesajı onaylayın. Bakiyesi olan bir hesapla canlı istekler henüz denenmedi.

Sorularda yalnızca güncel metin gönderilir (yanıt en fazla 1.024 token). DeepSeek sohbet geçmişini, otomatik rolleri veya harici komut satırı üzerinden görev devrini kullanmaz. Okuma ve yazma izniyle dosyalara değişiklik uygularken yalnızca listelenen dosyaların tam metni gönderilir (en fazla 256 KiB). Accora JSON değişikliklerini denetler. Yanıt sınırı 8.192 tokendır. Varsayılan model `deepseek-flash` yerine `deepseek-v4-pro` da seçilebilir.

## Gizlilik ve yerel denetim

- `%LOCALAPPDATA%\Accora` klasörünü gizli tutun. Dağıtım arşivinde etkin yapılandırma yoktur. Accora Windows kullanıcısının mevcut verilerini kullanır. SQLite ayarları, proje yollarını, görev üst verilerini ve kullanım toplamlarını saklar. Sohbet metni kaydedilmez. Yarım kalan ekip planı, görev metinleriyle birlikte, işin sürebilmesi için saklanır ve üç günden sonra kullanılmaz. Sağlayıcı araçları kimlik bilgilerini ve geçmişi saklayabilir. Profili kaldırmak diskteki oturumları silmez.
- Sağlayıcıya görev gönderdiğinizde salt okunur incelemelerde bile istemler, proje tanımlayıcıları ve seçilen kod paylaşılabilir. Gizli bilgileri paylaşmayın. Oturum açma, kota ve bakiye kontrolleri ile Git klonlama işlemleri de ağı kullanabilir. Accora arka planda zamanlanmış kota kontrolü yapmaz.
- Yerel komut satırı erişimi başlangıçta kapalıdır. Yerel komutları ve projeye özel erişimi yalnızca güvendiğiniz klasörlerde açın. Aynı Windows hesabındaki başka işlemler de onaylı klasörlerden bu erişimi kullanabilir. Ayrı terminaller ve üçüncü taraf uygulamalar kendi izinleriyle çalışır.
- Profiller başlangıçta yalnızca okuyabilir. Düzenleme için hem profilde hem projede yazma izni verin. Hedef listeleri yalnızca yazmayı sınırlar. Geniş yetki korumaları gevşetir. Gemini korumalı alan dışında çalışır ve Codex proje dosyalarını silebilir. Bu projelerde test komutu boşsa planlayıcı yaygın test araçlarından birini seçer, Accora bunu Windows izinlerinizle çalıştırır ve geçince kaydeder. Komut filtreleri her durumu kapsamaz. Sürüm kontrolü kullanın ve durdurduğunuz görevlerin bile değişikliklerini inceleyin.

Salt okunur inceleme için onaylı proje klasöründe kendi program yolunuzu ve profilinizi kullanın. Tüm komutlar için `accora.exe --help` çalıştırın.

```powershell
accora.exe run sample-dev "Tarih ayrıştırıcısını incele"
```

## Kaynaktan derleme

Windows x64 MSVC için kararlı Rust sürümü, Microsoft C++ Build Tools, Windows SDK ve WebView2 gerekir. Betik Cargo önbelleğini ve kilit dosyasını kullanır. Yeni bir bilgisayarda eksik bağımlılıkları indirmek için önce `cargo fetch --locked --target x86_64-pc-windows-msvc` çalıştırın.

```powershell
.\build.cmd test
.\build.cmd release
```

Testler hazır test verileriyle ve gizli bir WebView2 penceresiyle çalışır. Sağlayıcıda oturum açmanız gerekmez. Varsayılan çıktı `target\release\accora.exe` dosyasıdır. Taşınabilir araçlar için `ACCORA_TOOLS` değişkenini `cargo` ve `rustup` içeren kök dizine ayarlayın. Çıktılar bu dizinin altındaki `target` klasörüne yazılır.

## Lisans

Accora [MIT Lisansı](LICENSE) ile sunulur. Kopyalarda veya yazılımın önemli bölümlerinde telif hakkı ve lisans bildirimini koruyun. Bağımlılıklar kendi lisanslarına tabidir. Windows ZIP arşivi üçüncü taraf bildirimlerini içerir. Sağlayıcı araçları ve hesapları pakete dâhil değildir.
