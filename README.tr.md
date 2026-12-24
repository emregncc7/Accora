<p align="right">
  <a href="README.md">EN</a> · <strong>TR</strong><br>
  <sub><a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></sub>
</p>

![Accora](docs/readme-hero.svg)

İş ve kişisel yapay zekâ hesaplarınızı birbirinden ayrı tutun, Windows’taki herhangi bir yapay zekâ uygulamasından kullanın. Codex, Claude, Gemini veya bilgisayarınızdaki bir LM Studio modeline Accora’da bir kez giriş yapın, bütün kullanım limitlerini tek ekranda görün, sonra kullandığınız uygulamada “Accora’ya yaptır” deyin. DeepSeek de desteklenir.

[Başlangıç](#başlangıç) · [Komutlar](#komutlar) · [Sağlayıcı araçları](#sağlayıcı-araçları) · [Gizlilik](#gizlilik-ve-yerel-denetim) · [Kaynaktan derleme](#kaynaktan-derleme)

![İş ve kişisel hesaplar, limitleriyle birlikte tek ekranda](docs/overview.png)

## Neden Accora?

- **İş, iş hesabında kalır.** Görev yalnızca verildiği profilde çalışır. O profil meşgulse veya kotası doluysa Accora bunu söyler, işi asla başka bir hesaba geçirmez.
- **Her proje için siz seçersiniz.** Bir klasörde hangi hesapların çalışacağını ve ne yapabileceklerini işaretlersiniz. Diğerleri orada görünmez.
- **Hangi uygulama olursa olsun tek kapı.** Claude Code bir incelemeyi Codex’e verebilir, Codex Gemini’ye sorabilir, hepsi bilgisayarınızdaki modeli kullanabilir.
- **Bütün limitler tek ekranda.** 5 saatlik ve haftalık kullanım, sıfırlanmaya kalan süreyle.
- **Kendi beyni yoktur.** Kimin ne yapacağına konuştuğunuz uygulama karar verir. Accora görevi iletir ve cevabı getirir.

## Nasıl çalışır?

1. Kullandığınız her hesap için bir profil ekleyip bir kez oturum açın.
2. Ana sayfada **Uygulamalara tanıt** düğmesine bir kez basın. Accora; Claude Code, Codex, GitHub Copilot, OpenCode, Antigravity ve Windsurf’ün okuduğu `skills` klasörlerine kısa bir tanıtım dosyası yazar ve yerel komutları açar.
3. Bunlardan birinde yeni bir sohbet açıp “Accora’ya yaptır” veya “Bunu Accora’dan Codex İş’e incelet” deyin.
4. Yeni bir klasörde ilk komut bu pencereyi açar. Hesapları ve ne yapabileceklerini seçip onaylayın. Klasör Accora’ya proje olarak eklenir.

<p align="center"><img src="docs/picker.png" width="400" alt="Bir projenin hesaplarını ve yetkilerini seçme penceresi"></p>

Birden çok profil aynı anda farklı dosyalarda çalışabilir. Sonradan hesap eklemek için “Bu projeye hesap ekleyeceğim” deyin, pencere yeniden açılır. Hesap meşgulse uygulama Accora’dan beklemesini isteyebilir, görev hesap boşalınca başlar.

Uygulamanın bilgisayarınızda komut çalıştırabilmesi gerekir. Claude Desktop’ta Code sekmesi çalıştırabilir, Chat ve Cowork çalıştıramaz. Claude Code ile denendi. Antigravity’nin Accora’yı bulup hesapları listelediği görüldü. Diğer uygulamaların kendi belgelerine göre çalışması beklenir.

Yalnızca kullanma hakkınız olan hesapları, sağlayıcının koşullarına uygun kullanın. Accora hesapları dönüşümlü kullanmaz ve limitleri aşmaz.

## Kaynak kullanımı

![Boştaki masaüstü uygulamasının ve ayrı bir komut satırı çağrısının bellek kullanımı](docs/readme-resources.svg)

Pencere açıkken ve uygulama boştayken Microsoft Edge WebView2 dâhil 7 işlem toplam **177 MB civarında özel bellek** kullandı (çalışma kümesi yaklaşık 330 MB). Bunun yaklaşık 5–9 MB’ı Accora’nın kendi işlemine aitti. Ayrı bir komut satırı çağrısı yaklaşık 9 MB kullandı.

Accora hizmet kurmaz, zamanlanmış görev oluşturmaz ve telemetri göndermez. Pencereyi ve komut satırı aracını kapattığınızda çalışan Accora işlemi kalmaz. Veritabanı yerel bir SQLite dosyasında tutulur. Uygulama boştayken ağ bağlantısı gerekmez.

## Başlangıç

1. [Son sürümden](https://github.com/emregncc7/Accora/releases/latest) Windows ZIP dosyasını ve `SHA256SUMS.txt` dosyasını indirin. Program imzasızdır, Windows uyarı gösterebilir. Arşivi açmadan önce çıktıyı sağlama toplamı dosyasıyla karşılaştırın:

   ```powershell
   Get-FileHash .\accora-*-windows-x64.zip -Algorithm SHA256
   ```
2. Microsoft Edge WebView2 Runtime yüklü bir Windows x64 sisteminde ZIP dosyasını açıp `accora.exe` uygulamasını çalıştırın. Node.js gerekmez.
3. Accora Windows’un dilinde açılır: Türkçe, English, Deutsch, Español veya Français. Dili **Ayarlar**’dan değiştirebilirsiniz. Bazı komut satırı, sistem ve sağlayıcı iletileri Türkçe veya özgün dilinde kalır.
4. **12 profillik önizleme** ile sağlayıcıya bağlanmadan deneyin. Sonra **Profil ekle**’yi seçin, sağlayıcıyı ve adı belirleyin. **Kaydet ve oturum aç** sağlayıcının giriş ekranını açar.

## Komutlar

Bunları sizin yerinize yapay zekâ uygulamanız çalıştırır. İsterseniz proje klasöründe `accora.exe` dosyasının tam yoluyla kendiniz de kullanabilirsiniz.

| Komut | Ne yapar? |
| --- | --- |
| `accora profiles` | Burada izinli hesapları, limitlerini ve meşgul olup olmadıklarını listeler |
| `accora run <profil> "<soru>"` | Projeyi okur ve yanıtlar. Hiçbir şey yazmaz |
| `accora edit <profil> "<görev>"` | Görevi yapar ve dosyaları yazar |
| `accora accounts` | Projenin hesaplarını ve yetkilerini değiştirme penceresini açar |
| `accora status` · `accora stop <no>` | Görevleri gösterir veya durdurur |

`edit` ve `run`; `--model`, `--effort` ve `--wait <dakika>` seçeneklerini kabul eder. `edit` ile `--file <yol>`, yazmayı belirttiğiniz dosyalarla sınırlar.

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
- Yerel komutlar başlangıçta kapalıdır. **Uygulamalara tanıt** bunları açar, her yeni klasör yine onayınızı ister. Aynı Windows hesabındaki başka işlemler de onaylı klasörlerden bu erişimi kullanabilir. Ayrı terminaller ve üçüncü taraf uygulamalar kendi izinleriyle çalışır.
- Hesaplar yalnızca proje klasörüne yazar. Yetkilerini **Proje ve izinler** bölümünden istediğiniz zaman değiştirebilirsiniz. Var olan dosyaları düzenlemek için profilde de bu izin açık olmalıdır. Değişiklikleri sürüm kontrolünde inceleyin. Hesaplar komut çalıştırabiliyorsa komut süzgeçlerinin sınırları vardır ve Codex proje dosyalarını silebilir.

## Kaynaktan derleme

Windows x64 MSVC için kararlı Rust sürümü, Microsoft C++ Build Tools, Windows SDK ve WebView2 gerekir. Betik Cargo önbelleğini ve kilit dosyasını kullanır. Yeni bir bilgisayarda eksik bağımlılıkları indirmek için önce `cargo fetch --locked --target x86_64-pc-windows-msvc` çalıştırın.

```powershell
.\build.cmd test
.\build.cmd release
```

Testler hazır test verileriyle ve gizli bir WebView2 penceresiyle çalışır. Sağlayıcıda oturum açmanız gerekmez. Varsayılan çıktı `target\release\accora.exe` dosyasıdır. Taşınabilir araçlar için `ACCORA_TOOLS` değişkenini `cargo` ve `rustup` içeren kök dizine ayarlayın. Çıktılar bu dizinin altındaki `target` klasörüne yazılır.

## Lisans

Accora [MIT Lisansı](LICENSE) ile sunulur. Kopyalarda veya yazılımın önemli bölümlerinde telif hakkı ve lisans bildirimini koruyun. Bağımlılıklar kendi lisanslarına tabidir. Windows ZIP arşivi üçüncü taraf bildirimlerini içerir. Sağlayıcı araçları ve hesapları pakete dâhil değildir.
