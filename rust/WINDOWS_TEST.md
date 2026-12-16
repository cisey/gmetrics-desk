# GMetrics Desk Rust — Windows önizleme

Bu paket yalnız rust-migration dalından üretilir. Main / Python sürümü korunur.

1. ZIP'i ayrı bir klasöre çıkarın.
2. gmetrics-desk.exe dosyasını çalıştırın. Paket herhangi bir OAuth bilgisi içermez.
3. Uygulamadaki kimlik/ayar klasörüne mevcut client_secret.json dosyanızın bulunduğu klasörü yazın.
4. İsterseniz eski Python tokenını kullanın veya yeni tarayıcı girişi yapın. Oturumu hatırlama isteğe bağlıdır ve Windows Kimlik Bilgisi Yöneticisi kullanılır.
5. GA4, Search Console, AdSense kaynaklarını seçin. Son 7 gün ve karşılaştırma ile Getir'e basın.
6. Aynı tarihleri ve filtreleri Python sürümünde seçerek metrikleri karşılaştırın. GA4 tarih/saat dilimi ve AdSense para birimi aynı olmalıdır.
7. AD+GA, temiz/şüpheli günlük, site eşleştirme, sütun sıralaması, CSV ve Markdown çıktılarını kontrol edin.
8. Durdur düğmesini, ağ kesintisini, yeniden başlatmayı, kayıtlı oturumu silmeyi kontrol edin.
9. CSV'yi Excel'de açın; Türkçe karakterler, sayılar ve ayraçların doğru olduğunu doğrulayın.

SHA256SUMS.txt yürütülebilir dosyanın kontrol toplamını içerir. PowerShell: Get-FileHash .\gmetrics-desk.exe -Algorithm SHA256

İmzalanmamış geliştirme derlemesidir. Windows uyarısı çıkarsa dosya kaynağını ve hash değerini kontrol edin. Güvenlik yazılımını kapatmayın.

Henüz gerçek Google hesabı ile doğrulanmamıştır; onaydan önce main ile birleştirmeyin. Raporları veya kimlik bilgilerini GitHub'a yüklemeyin.

Ek çevrimdışı kontrol (PowerShell):

    $p = Start-Process .\gmetrics-desk.exe -ArgumentList '--self-test' -Wait -PassThru
    $p.ExitCode

0 başarılıdır. Bu kontrol gerçek OAuth veya pencere davranışını test etmez. Search Console ayrıntı satırları eksik olabilir; AD+GA için her iki kaynağın saat dilimini ve AdSense site kapsamını doğrulayın.

Yeni paketlerde BUILD_COMMIT.txt dosyası derlenen kaynak commit'ini gösterir. Test sonucu bildirirken bu kimliği ekleyin.

Ek denetim: farklı GA4 mülkleri arasında geçiş yapın; eski SC/AdSense sitesi sessizce kalmamalı. Birden fazla adayda manuel seçim beklenir. AdSense site eşleşmezse açıkça site veya tüm hesap seçin. Bağlantı kesilince ekrandaki raporlar temizlenir; önceden dışa aktarılmış dosyalar silinmez.

Denetim kabulü: yeni tarayıcı girişiyle farklı hesabı seçin; yerel kasa silmenin Google iznini iptal etmediğini kontrol edin. Tema ve çıktı klasörünü değiştirip yeniden açın. Birden fazla raporu farklı başlıklarla sıralayın; CSV ve Markdown sırası aynı olmalı. Zararsız geniş karakterli formül benzeri metinleri Excel'de aç/kaydet/aç ile kontrol edin. Kimlik dosyalarını Git deposunun dışındaki özel bir klasörde tutun. CSV güvenliği kullanılan elektronik tablo uygulamasına bağlıdır.

## Windows gereksinimleri ve derleme izi

Paket x64 Windows/MSVC içindir; Python, Rust veya Visual Studio kurulması gerekmez. VCRUNTIME140.dll ve UCRT/OpenGL sistem bileşenleri gereklidir. Temiz, güncel Windows'ta eksikse yalnız Microsoft'un resmi x64 Visual C++ v14 Redistributable paketini kullanın: https://learn.microsoft.com/tr-tr/cpp/windows/latest-supported-vc-redist/ . Grafik sürücüsü ve pencere açılışı ayrıca sınanmalıdır. İmzasız önizleme, üretim sürümü değildir. BUILD_COMMIT.txt ilk satırında commit, sonraki satırlarda Rust/Cargo ve runner bilgisi bulunur. Hash bütünlük kontrolüdür, Authenticode imzası veya bit düzeyinde tekrar üretim değildir. Fiziksel temiz Windows 100/150/200% DPI ve gerçek Google/Excel kabulü henüz yapılmadı.

İkinci denetim: kimlik dosyası olmayan temiz klasörde uygulamayı açıp tema ve çıktı yolunu değiştirin; kapatıp açınca korunmalı. Windows kullanıcı tercihleri %LOCALAPPDATA%/GMetricsDesk/ui-preferences.json içinde, kimlik profilinden ayrı saklanır. Yazma hatasında yeniden deneme mesajı görülmeli. AD+GA oranı engellenirse rapor notundaki somut nedeni inceleyin (URL-prefix, www, tüm hesap, zone, tarih, izin); alias otomatik eşdeğer sayılmaz.

## Fiziksel kabul kayıt formu

Test edilen BUILD_COMMIT.txt ilk satırı, Windows sürümü, ekran ölçeği ve test tarihi yazılmalı. Aşağıdaki senaryolarda sonuç (geçti/kaldı/uygulanamadı), gözlem ve varsa hata metni kaydedilmeli. Ekran görüntüsünde kişisel Google hesabı, mülk adı, site adı ve finans verisi gizlenmeli; token/kimlik dosyası paylaşılmamalı.

- ZIP ve EXE SHA256, normal GUI açılışı, self-test; 100/150/200% DPI.
- Kimliksiz tema/çıktı yolu değiştirip kapat/aç; iki ayrı Google oturumu, kısmi izin, yenileme, kasaya hatırlama/silme.
- Aynı bitmiş dönem, aynı saat dilimi ve kaynak kapsamında 33 rapor; Python ve Google paneli, gerçek sıfır/eksik değer, yetki kısıtı, 4/7 gün; SC byProperty/byPage ve AD+GA kapsam retleri.
- Durdur: isteğin ağda beklediği ve retry beklemesi olduğu iki farklı senaryoda geçen süre; iptal sonrası yeni rapor yayımı olmamalı. Blocking istek zaman aşımına kadar bekleyebilir.
- CSV/Markdown sırası, Türkçe, pipe karakteri, Excel aç/kaydet/aç ve mevcut dosyaya yazmama. Disk/kilit hatasını yalnız geçici test klasöründe dene.
- 50 bin satırlık raporda süre ve arayüz kullanılabilirliği; gerçek performans ölçümü ayrı tutulur.

Başarısız veya uygulanamayan senaryolar başarılı sayılmaz. Main'e geçiş için açık kullanıcı onayı gerekir.

## İsteğe bağlı ZIP doğrulama (Python 3, yalnız kontrol için)

Depodaki `rust/tests/verify_package.py` ile ZIP'i açmadan kontrol etmek mümkündür. GitHub Actions artifact sayfası/API'sindeki SHA256 değerini ve tam kaynak commit'ini ayrı güvenilir kaynaktan alın:

    python verify_package.py gmetrics-desk-rust-preview-windows.zip --commit TAM_40_HANELI_COMMIT --zip-sha256 ZIP_SHA256

Araç ZIP/EXE hash'i, kesin beş üyeli liste, commit, CRC ve x64 PE32+ başlığını kontrol eder; dosya çıkartmaz veya EXE çalıştırmaz. İç manifest tek başına kaynağı ispatlamaz. Bu kontrol Authenticode, antivirüs, normal pencere veya canlı Google testi yerine geçmez. Python kurmak uygulamayı çalıştırmak için gerekli değildir.


MSVC hedefi için deterministik linker ayarı `rust/.cargo/config.toml` dosyasındadır. Temiz build karşılaştırması ham EXE hash'lerini ölçer; farklı hash başarısız kabul edilir. Bu ayar farklı Windows makinelerinde birebir üretimi veya Authenticode imzasını garanti etmez.
