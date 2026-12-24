<p align="right">
  <a href="README.md">EN</a> · <strong>TR</strong><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

İş ve kişisel yapay zekâ hesaplarınızı birbirinden ayrı tutun, Windows’taki herhangi bir yapay zekâ uygulamasından kullanın. Codex, Claude, Gemini veya bilgisayarınızdaki bir LM Studio modeline Accora’da bir kez giriş yapın, bütün kullanım limitlerini tek ekranda görün, sonra kullandığınız uygulamada “Accora’ya yaptır” deyin. DeepSeek de desteklenir.

[Başlangıç](#başlangıç) · [Sağlayıcı araçları](#sağlayıcı-araçları) · [Kaynaktan derleme](#kaynaktan-derleme)

## Nasıl çalışır?

1. Kullandığınız her yapay zekâ için bir profil ekleyip bir kez oturum açın.
2. Ana sayfada **Uygulamalara tanıt** düğmesine bir kez basın. Accora; Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity ve Windsurf’ün okuduğu `skills` klasörlerine kısa bir tanıtım dosyası yazar ve yerel komutları açar.
3. Bunlardan birinde yeni bir sohbet açıp “Accora’ya yaptır” veya “Bunu Accora’dan Codex’e incelet” deyin. Uygulama dosya değişikliklerini `accora edit`, salt okunur soruları `accora run` ile gönderir. Yeni bir klasörde ilk komut bir pencere açar: o projede çalışacak hesapları ve ne yapabileceklerini seçersiniz, uygulama yalnızca onları görür. Uygulamanın bilgisayarınızda komut çalıştırabilmesi gerekir: Claude Desktop’ın Code sekmesi kullanabilir, Chat ve Cowork sekmeleri kullanamaz.

Görev yalnızca verildiği profilde çalışır. O profil meşgulse veya kotası doluysa Accora bunu söyler, işi asla başka bir hesaba geçirmez. İş profilinizi yalnızca iş projenize bağlayabilirsiniz, böylece başka projede kullanılmaz. Birden çok profil aynı anda farklı dosyalarda çalışabilir.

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
4. **Projeler → +** üzerinden mevcut bir klasörü seçin, boş bir alt klasör oluşturun veya bir Git deposunun son sürümünü HTTPS üzerinden klonlayın.

## Sağlayıcı araçları

Gereken araçları kendiniz kurun, `PATH` değişkenine ekleyin ve Accora’yı yeniden açın.

| Sağlayıcı | Araç | Destek |
| --- | --- | --- |
| Codex | `codex.exe` | Profiller, kota kontrolü, inceleme ve izinle düzenleme |
| Claude | Claude Code CLI (`claude.exe`) | Profiller, kota kontrolü, inceleme ve izinle düzenleme |
| Gemini | Antigravity CLI (`agy.exe`) | Tek ortak yerel Google oturumu, kota kontrolü, inceleme ve izinle düzenleme |
| LM Studio | `127.0.0.1:1234` | Model yüklü yerel sunucu |
| DeepSeek | Windows `curl.exe` | Ücretli API, bakiye, doğrudan sorular ve listedeki dosyaları düzenleme |
| Git | `git.exe` | İsteğe bağlı klonlama |

**Kotalar.** Oturum açtıktan sonra kotaları yenileyin. Genel bakış kullanılan oranı gösterir. Yeşil son 15 dakikada ölçüm yapıldığını, sarı ölçümün eskidiğini, kırmızı kotanın dolduğunu veya kontrolün başarısız olduğunu, gri ise veri olmadığını belirtir. Diğer uygulamalar iki kontrol arasında kota tüketebilir.

**Token sayımı.** Sayaçlar yalnızca Accora’nın yönettiği ve kullanım verisi bildiren çağrıları kapsar. Bağımsız terminaller ve harici uygulamalar kapsam dışıdır. Hızlı mod tüketimi artırabilir.

**DeepSeek.** Kaydedilmiş profile bir [API anahtarı](https://platform.deepseek.com/) girin. Bağlantı kurulurken bakiye kontrol edilir. Bağlantıyı kestiğinizde veya uygulamadan çıktığınızda anahtar silinir. Ücretsiz sohbet uygulaması [API ücretlerini](https://api-docs.deepseek.com/quick_start/pricing/) karşılamaz. Profili doğrudan seçin ve her ücretli mesajı onaylayın. Bakiyesi olan bir hesapla canlı istekler henüz denenmedi.

Sorularda yalnızca güncel metin gönderilir (yanıt en fazla 1.024 token). DeepSeek sohbet geçmişini kullanmaz. Okuma ve yazma izniyle dosyalara değişiklik uygularken yalnızca listelenen dosyaların tam metni gönderilir (en fazla 256 KiB). Accora JSON değişikliklerini denetler. Yanıt sınırı 8.192 tokendır. Varsayılan model `deepseek-flash` yerine `deepseek-v4-pro` da seçilebilir.

Yazmayı belirli dosyalarla sınırlamak için `--file` kullanın. LM Studio ile düzenleme yaparken bu seçenek zorunludur.

## Gizlilik ve yerel denetim

- `%LOCALAPPDATA%\Accora` klasörünü gizli tutun. Dağıtım arşivinde etkin yapılandırma yoktur. Accora Windows kullanıcısının mevcut verilerini kullanır. SQLite ayarları, proje yollarını, görev üst verilerini ve kullanım toplamlarını saklar. Sohbet metni kaydedilmez. Sağlayıcı araçları kimlik bilgilerini ve geçmişi saklayabilir. Profili kaldırmak diskteki oturumları silmez.
- Sağlayıcıya görev gönderdiğinizde salt okunur incelemelerde bile istemler, proje tanımlayıcıları ve seçilen kod paylaşılabilir. Gizli bilgileri paylaşmayın. Oturum açma, kota ve bakiye kontrolleri ile Git klonlama işlemleri de ağı kullanabilir. Accora arka planda zamanlanmış kota kontrolü yapmaz.
- Yerel komut satırı erişimi başlangıçta kapalıdır. Yerel komutları ve projeye özel erişimi yalnızca güvendiğiniz klasörlerde açın. Aynı Windows hesabındaki başka işlemler de onaylı klasörlerden bu erişimi kullanabilir. Ayrı terminaller ve üçüncü taraf uygulamalar kendi izinleriyle çalışır.
- **Proje ve izinler** bölümünde masaüstü erişimini ve dosya yazma iznini kontrol edin. Düzenleme için profilin de yazma izni gerekir. Ayarlardan yeni projelere ve profillere komut çalıştırma ve paket kurma dâhil tam yetki verebilirsiniz. Değişiklikleri sürüm kontrolünde inceleyin. Geniş yetkide komut süzgeçlerinin sınırları vardır ve Codex proje dosyalarını silebilir.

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
