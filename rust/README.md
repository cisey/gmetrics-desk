# GMetrics Desk — Rust geçişi

Python uygulaması korunur. Main dalına birleştirme yalnızca kullanıcı Windows'ta denedikten ve açıkça onayladıktan sonra yapılır.

## Windows geliştirme

Rust stable ve Visual Studio C++ Build Tools kurulu PowerShell:

    cd rust
    cargo test
    cargo run
    cargo build --release

Çıktı: target/release/gmetrics-desk.exe

## Kullanım (geliştirme sürümü)

Mevcut Python uygulamasındaki client_secret.json dosyasının bulunduğu klasörü arayüzde seçin (varsayılan olarak otomatik aranır). Google'a bağlanın; aynı klasörde uygun Python token.json varsa yalnızca okunur ve yenilenir, yoksa tarayıcıda izin istenir. Yeni token varsayılan olarak bellekte tutulur. Windows'ta isteğe bağlı olarak yenileme anahtarı Windows Kimlik Bilgisi Yöneticisi'nde saklanır; düz metin Rust token dosyası yoktur. Eski Python oturumunu kullanma seçeneği kapatılabilir. Bağlantıyı kesmek yerel erişimi sonlandırır; kayıtlı Rust oturumunu silme ayrı bir düğmedir (Google tarafında izni iptal etmez). Hesapları ve tarih aralığını seçip Getir'e basın. Soldan raporu seçin, başlıkla sıralayın; CSV veya tümünü Markdown kaydedin. Çıktı klasörü düzenlenebilir. Mevcut ayarlar ilk kullanımda okunur, Rust ayarları ayrı ayarlar-rust.json dosyasına yazılır.

## Durum

1. 33 rapor tanımı, tarih hesapları, Türkçe biçimlendirme, dönem karşılaştırma, site eşleştirme, CSV/Markdown tablo çıktısı.
2. OAuth masaüstü PKCE/state/loopback, Python refresh tokenını yalnızca okuma, bellek içi oturum, üç Google API REST istemcisi, kaynak listeleme, rapor motoru, birleşik rapor için önbellek.
3. Arka plan işçisi, canlı hesap ve site seçimleri, otomatik eşleştirme, tarih ve trafik filtreleri, tablo görüntüleme/sıralama, açık/koyu tema, ayrı ayar dosyası, çakışmayan CSV/Markdown çıktıları ve hata/ilerleme göstergesi.

## Kalan işler

- CI derleme ve test sonuçlarının doğrulanması; gerçek Google hesabıyla Windows kabul testi.
- Windows kimlik deposu gerçek hesapla doğrulama, Cargo.lock, paket doğrulaması.
- Ayar/rapor karşılaştırma testleri, hata senaryoları ve çevrimdışı HTTP entegrasyon testleri.
- Arayüzün fiziksel Windows ortamında kullanılabilirlik kontrolü.

Kimlik bilgilerini, ayarları ve rapor çıktılarını Git'e eklemeyin. Python kaynakları ve ayarları değiştirilmez. Bu aşama işlevsel önizleme adayıdır, doğrulanmış sürüm değildir.

Kaynaklar: https://developers.google.com/identity/protocols/oauth2/native-app ; https://developers.google.com/adsense/management/reference/rest/v2/accounts.reports/generate ; https://developers.google.com/analytics/devguides/config/admin/v1/rest/v1beta/accountSummaries/list

4. Windows Credential Manager ile isteğe bağlı kalıcı oturum, kayıt silme ve Python tokenını kullanmama seçenekleri eklendi. Windows dışı platformlarda yalnız bellekte oturum.

5. GA4 sınırlı sayfalama ve yinelenen satır tespiti; raporlar arasında iptal ve kısmi Markdown etiketi; Windows önizleme paketi (EXE, SHA256, Cargo.lock, kabul testi belgesi). CI lock dosyası üretip kilitli derler; depo lock dosyası henüz eklenmedi. Gerçek Google hesabı, Windows kimlik deposu ve güncel derleme doğrulanmadan bitmiş kabul edilmez.

6. Çevrimdışı sahte taşıyıcıyla 33 raporun yürütülmesi, cache istek sayıları, kısmi hata ve iptal testleri; Python davranışlarıyla karşılaştırmalı tarih, sayı, tablo, ayar ve çıktı testleri. Bozuk/tekrarlı API yanıtları hata olarak gösterilir. Ayar yazımı benzersiz geçici dosya ile atomik değiştirmeye geçirildi. Bu testler gerçek Google sunucusunu veya OAuth hesabını kullanmaz.

7. Resmi Google REST belgeleriyle Search Console uç noktası eşleştirildi. Search Console veri kapsamı ve AD+GA saat dilimi/tüm hesap uyarıları rapor ve Markdown'da gösterilir; ekranda alınmış raporun gerçek tarih aralığı görünür. Release EXE çevrimdışı --self-test ile CI'da çalıştırılır; Python temel test paketi ayrı CI işi olarak korunur. Bu denetimler canlı Google hesabını doğrulamaz.

API kaynakları: https://developers.google.com/webmaster-tools/v1/searchanalytics/query ; https://developers.google.com/analytics/devguides/reporting/data/v1/rest/v1beta/properties/runReport ; https://developers.google.com/adsense/management/reference/rest/v2/accounts.reports/generate

8. Önceki Windows paketi (23d025c) ZIP ve SHA256 olarak doğrulandı. Python temel testleri 12/12 başarılı; f53776a Rust test adımı da başarılı, release/self-test sonucu ayrıca izlenir. Çıktı klasörü doğrulaması, CI önbelleği, paket commit kimliği ve bağımlılık kilidini gözden geçirerek depoya alma için salt okunur ayrı iş akışı eklendi. Kilit dosyası henüz depoya yazılmadı; lock varsa CI artık onu yeniden üretmez.

9. Cargo.lock gerçek Cargo çıktısından depoya eklendi (862f15f). CI artık kilit dosyası olmadan devam etmez; geçici lock capture iş akışı kaldırıldı. Kilitli son Windows derlemesi ve gerçek hesap kabul testi henüz doğrulanmadı.

10. Kod incelemesi: önceki GA4 seçimine ait SC/AdSense sitesinin yanlışlıkla kalması önlendi; birden fazla aday varsa otomatik seçim yapılmaz, AdSense eşleşmezse site veya tüm hesap açıkça seçilmelidir. Boş ortalama/oran/sıra değerleri sıfır olarak gösterilmez (normal rapor tabloları). Ekrandaki rapor kaynakları gösterilir; bağlantı kesilince bellekteki tablolar temizlenir, önceden kaydedilen dosyalar korunur. Gerçek hesap ve fiziksel Windows GUI testi hâlâ gerekli. Bu, geliştirici kod incelemesidir, bağımsız dış denetim değildir.

11. Temiz/şüpheli özetinde eksik ortalama/oranlar boş gösterilir. AD+GA günlük birleşimde eksik kaynak satırları ve hesaplanamayan 1000 oturum başına gelir boş bırakılır; eksik kazanç yanlışlıkla sıfır gelir sayılmaz. Bu, Python'daki varsayılan sıfır doldurma davranışından bilinçli doğruluk farkıdır.

## Bağımsız denetim düzeltme süreci

Dot'un 16 Aralık 2026 tarihli 17 bulgusu [AUDIT_TRACKER.md](AUDIT_TRACKER.md) dosyasında izlenir. Bu kayıtlar tamamlanmış iş iddiası değildir. 8e4d9fb denetim temeli; main'e birleştirme yasak. İlk düzeltme eksik değerleri sıfırdan ayırır, üretim GA/AdSense başlık doğrulaması, günlük metrik ve son rapor iptal regresyonlarını ekler. SC yasal boş yanıtı bilinmeyen değer olarak korunur. Önceki sıfır varsayımını bekleyen tek test artık daha sıkı boş ve değişim beklentisine sahiptir; yeni açık sıfır testi -100% değerini zorunlu kılar. CI henüz doğrulanmadı.

Denetim 2: GMD-02/03 kapsam ve saat dilimi güvenlik kapısı; gerçek kaynak doğrulaması olmadan AD+GA oranı boş. UI kaynakları elle seçilir; benzer ad yalnız öneridir. Kaynak metadata ve bilinmeyen/farklı para birimi açıklamaları; SC final veri ve kısmi gün uyarısı. Ayrıntı ve kalan işler AUDIT_TRACKER.md. Bu değişiklikler gerçek hesapta henüz doğrulanmadı.

Denetim 3: sınırlı retry ve iptal kontrolleri, günlük bağımlılık hatalarının yeniden istenmemesi, yanlış metrik sütunu mutasyon kontrolü. Blocking HTTP anında kesilemez; Windows ve gerçek Google ölçümü gerekli. Ayrıntı AUDIT_TRACKER.md.

Denetim 4: açık yeni hesap girişi, yerel oturum kaynağı, CSV/Markdown kaçışı, atomik çıktı, görünümle aynı dışa aktarma sırası, kalıcı tema ve klasör, etkin kanal listesi ve paket izin listesi. AUDIT_TRACKER.md'de kalan testler açık tutulur.

Denetim 5: GMD-13/14/17 — sabit Rust sürümü, CI action SHA'ları, Windows runtime gereksinimleri, PR format/Clippy kapısı ve [bağımlılık bakım planı](DEPENDENCY_REVIEW.md). Format/Clippy henüz geçmedi; CI gerçek çıktısı ile düzeltme yapılır. Fiziksel Windows, canlı hesap, Excel ve bağımsız tekrar denetimi gereklidir.

İkinci bağımsız denetim: GMD-21/22 düzeltmeleri, kimliksiz UI tercihleri ve RPM ret gerekçeleri. Yeni testler bekliyor, ayrıntılar AUDIT_TRACKER.md.

Üçüncü denetim öncesi [22 bulgu kabul matrisi](THIRD_AUDIT_ACCEPTANCE.md): bağımsız kapanışlar, teknik kanıt ve fiziksel kabul ayrı tutulur.


800f227 aynı SHA CI: 78 Rust, 12 Python, dört mutasyon ve strict kalite başarılı. Üçüncü denetim GMD-23/24 için yeni regresyonlar geçti; bağımsız kapanış ve fiziksel kabul bekliyor. [Windows kabul kaydı](WINDOWS_TEST.md), [24 bulgu takibi](AUDIT_TRACKER.md). Ayrı temiz build karşılaştırma iş akışı eşitliği ölçer, imzalı/bağımsız makinelerde tekrar üretilebilirliği garanti etmez.

İsteğe bağlı çevrimdışı paket doğrulayıcı: `rust/tests/verify_package.py` (Python standart kütüphanesi). ZIP ve commit için dışarıdan beklenen kimlik değerlerini kullanır; EXE'yi çalıştırmaz. Windows CI gerçek paket klasörünü ve olumsuz örnekleri kontrol eder. Kullanım WINDOWS_TEST.md içinde.

33 raporun tanım eşdeğerliği için `python rust/tests/check_inventory.py` çalıştırılabilir (Python ve Rust geliştirme araçları gerekir). Derlenmiş Rust tanımları ile Python config ve günlük özel raporun gerçek metrik override'ı karşılaştırılır. Bu, canlı Google değerlerinin eşitliği anlamına gelmez.

2282ad5: 84 Rust, 12 temel Python, 5 paket doğrulama testi, 4 mutasyon, 33/33 tanım karşılaştırması, strict kalite ve Windows paket başarılı. İki temiz EXE'nin 24 baytlık farkı COFF/debug metadata'sında gözlendi. Deterministik MSVC link ayarı eklendi ve ham EXE eşitliği yeni temiz build işinde zorunlu; sonuç henüz doğrulanmadı.

## Güncel Windows kabul adayı

[93e88f1 kabul adayı, paket ve doğrulama kanıtı](RC_ACCEPTANCE.md). Bütün normal CI ve aynı ortamda iki temiz EXE karşılaştırması başarılı. Fiziksel kullanıcı kabulü ve açık bağımlılık bakım uyarıları devam ediyor; ayrı derleme işleri arası eşitlik kanıtlanmadı. Main'e birleştirme yok.

## Dördüncü bağımsız denetim

[Son denetim karar özeti ve 27 bulgu takibi](FOURTH_AUDIT_DECISION.md). Dot 93e88f1'i fiziksel kullanıcı kabulüne hazır buldu; test öncesi zorunlu kod düzeltmesi yok. GMD-25/26/27 kabul engeli olmayan açık iyileştirmelerdir. Sabit [Windows kabul adayı](RC_ACCEPTANCE.md) değiştirilmez; main'e merge yalnız fiziksel kabul ve açık kullanıcı onayı sonrası.
