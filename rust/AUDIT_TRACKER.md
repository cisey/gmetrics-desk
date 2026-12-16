# Dot bağımsız denetimi — bulgu takip defteri
Tarih: 2026-12-16. Denetlenen Rust: 8e4d9fb74df3b29778ad49ac7a301587772d39c2. Python: 39d577cefed31a5c91773e1a9761bf7d2d060ef5.
Kaynak: Kullanıcının yüklediği GMETRICS_DESK_RUST_BAGIMSIZ_DENETIM.md.txt. Bu tablo raporun yerine geçmez.
Denetim kararı: önizleme; üretime ve main ile birleştirmeye hazır değil.
Kanıt: Dot Linux ve Windows CI 34 Rust, 12 Python testi; fmt ve clippy başarısız. Mutasyon mevcut testlerden geçti; ayrı fixture yakaladı. Fiziksel Windows/gerçek hesap denenmedi.
Durumlar: açık, uygulama kısmi, test bekliyor, doğrulandı. Doğrulandı yalnızca aynı commit kanıtıyla.

| ID | Önem | Bulgu | Durum | Kabul / kalan |
|---|---|---|---|---|
| GMD-01 | Yüksek | Ölçülmemiş gelir/sayım sıfır | CI geçti, dış kabul açık | Gerçek sıfır -100%, eksik boş, günlük ayrım ve normal özet; kısmi kalite metadata GMD-04 ile |
| GMD-02 | Yüksek | Yanlış otomatik eşleme ve birleşik kapsam | CI geçti, dış kabul açık | Tam kimlik, öneri ve açık onay; yanlış/tüm hesapta RPM yok |
| GMD-03 | Yüksek | Para birimi/saat dilimi | CI geçti, dış kabul açık | GA/AD metadata, görünür birim, farklı dilimde RPM yok |
| GMD-04 | Yüksek | Şema ve kısmi veri | Uygulama kısmi | Üretim başlık ve tarih alanı kontrolü eklendi; metadata, boş neden, tipler, kalite ve kaynak listesi hâlâ açık |
| GMD-05 | Orta | Tarih/SC kesinleşme | Uygulama kısmi | PT ve gerçek kapsam; taze veri/boş tarih |
| GMD-06 | Orta | Kota/sayfalama/başarısız tekrar | Uygulama kısmi | GA değişen toplam kontrolü; retry, limit, cache ve taşıyıcı testleri açık |
| GMD-07 | Yüksek | İptal gecikmesi/son rapor | Uygulama kısmi | Son rapor kontrolü ve test eklendi; ağ ve OAuth iptal, gecikme ölçümü açık |
| GMD-08 | Orta | Oturum kaynağı/hesap değişimi | Uygulama kısmi, CI bekliyor | Ayrı giriş, kasa silme/Google izni, kısmi kapsam |
| GMD-09 | Orta | CSV/Markdown enjeksiyon | Uygulama kısmi, CI bekliyor | Geniş karakterler, güvenli Markdown, Excel |
| GMD-10 | Orta | Görünen sıra dışa aktarımda yok | Dot ikinci denetimde tamamen çözüldü | Sıra, 200 sınırı, Türkçe karşılaştırma |
| GMD-11 | Orta | Tema/yol/DPI | Uygulama kısmi, CI bekliyor | Kalıcı tercihler, Windows GUI, ölçüm |
| GMD-12 | Yüksek | Zayıf fixture/mutasyon | Uygulama kısmi | 111/112/211/212 regresyonu eklendi; mutasyonun CI'da kırılması, gerçek parser→tablo→çıktı zincirleri açık |
| GMD-13 | Orta | Temiz Windows/runtime/tekrar üretim | Uygulama kısmi | Runtime belgesi, sabit zincir, fiziksel Windows |
| GMD-14 | Orta | Format/Clippy/PR kapısı | Dot ikinci denetimde tamamen çözüldü | Uyarı bastırmadan düzeltme, PR CI |
| GMD-15 | Orta | Atomik çıktı ve kimlik hijyeni | Uygulama kısmi, CI bekliyor | Geçici dosya, paket izin listesi, disk hata testleri |
| GMD-16 | Düşük | Kanal filtresi etiketi | Dot ikinci denetimde tamamen çözüldü | Gerçek kanal listesi ve profil |
| GMD-17 | Düşük | Bağımlılık bakım uyarıları | Uygulama kısmi | chrono/paste/ttf-parser ters bağımlılık ve bakım planı |

## Değişiklik 1
Eksik veri ve şema, GA toplam değişimi, son rapor iptal ve ayırt edici günlük metrik fixture. Önceki testin eksik sayımda 0 bekleyen assertion'ı bilinçli olarak daha sıkı hale getirildi; hiçbir test silinmedi. Aynı işlev gerçek 0 için ayrı testle korunur. Test sonuçları bekliyor. Fiziksel Windows ve gerçek Google hesabı kabulü olmadan kapatma yok.

## Değişiklik 2
acfbab5 için Windows kilitli test, release, self-test, paket ve Python CI başarılı (49739474073). GMD-02/03: benzer ad yalnız öneri; sabit kimlikli açık eşleme, SC domain tam eşitliği, gerçek GA hostName/eventCount kontrolü ve aynı saat dilimi/AdSense tarih/kaynak kalite şartı. Bilinmeyen veya farklı kapsamda oran boş. GA/AdSense metadata, para birimi, gerçekleşen AdSense aralığı, genel kalite işaretleri UI/CSV/Markdown'a eklenir. Parasal değişimde farklı/bilinmeyen para birimi engellenir. SC final isteği ve tazelik uyarısı eklendi. HostName kontrolü tüm sitenin kapsandığını kanıtlamaz; açık kullanıcı onayı gerekli; canlı hesap kabulü yok. API uyarılarının ayrıntıları ve SC gerçek kesinleşen gün, kalite etkisi ve tip denetimi hâlâ açık. Önceki 33 rapor fixture'ının beklediği birleşik oran aynen korunur; pozitif fixture artık açık eşleme ve kaynak metadata içerir, negatif fixture oranı boş zorunlu kılar. Yeni commit test bekliyor. Kaynaklar: https://developers.google.com/analytics/devguides/reporting/data/v1/rest/v1beta/ResponseMetaData ; https://developers.google.com/adsense/management/reference/rest/v2/ReportResult ; https://developers.google.com/adsense/management/reference/rest/v2/accounts .

## Değişiklik 3
GMD-06/07: ortak iptal işareti, her API isteği ve yeniden deneme öncesi/sonrası kontrol, 12 saniye HTTP timeout (5 saniye connect), 250 istek tavanı, 429/500/502/503/504 ve geçici ağ hatalarında en fazla iki retry, Retry-After 10 saniyeden uzunsa yeniden deneme yok, tek 401 yenileme. OAuth callback döngüsünde iptal, giriş durdurma düğmesi. Çalışan blocking HTTP isteği anında kesilemez; fiziksel gecikme ölçümü ve OAuth tarayıcı davranışı hâlâ açık. Rapor yayınından önce ve bitişte iptal; başarılı/başarısız günlük alt istekler aynı çekimde ayrı saklanır. Retry politikası, iptal bekleyişi ve başarısız cache fixture'ları eklendi. GMD-12: mevcut testlere dokunmadan yanlış temiz etkileşimli sütun mutasyonu için izole CI deneyi eklendi; önce özgün test başarılı, sonra yanlış kodun aynı testte assertion ile başarısız olması gerekir. Yeni testler bekliyor. Transport fixture'ları, gerçek Windows ölçümü, format/Clippy ve diğer bulgular açık.

## Değişiklik 4
3789e90 için Windows/Python CI başarılı (44 Rust, 12 Python); cfcc829 CI henüz bitmedi. GMD-08: bağlantı kökeni görünür, yeni tarayıcı girişinde Windows/Python tokenları atlanır, açık hesap seçimi; yerel silme Google izni değildir, resmi Google ayarları bağlantısı. Kısmi OAuth izinleri ve gerçek hesap/kasa testi açık. GMD-09: ASCII/geniş formül başlatıcıları, baştaki görünmez karakterler, Markdown HTML/işaretleme kaçışı; gerçek Excel davranışı henüz açık. GMD-10: satır sıralaması tabloya uygulanır, her raporda ayrı sıralama korunur, CSV ve Markdown aynı düzeni kullanır; Türkçe I/İ ve satır renk metadata testi. GMD-11: tema/çıktı yolu kalıcı; fiziksel DPI, büyük tablo ölçümü açık. GMD-15: geçici dosyaya yaz/sync, persist_noclobber; yarım yazma ve çakışma sentetik testleri; paket izin listesi; gerçek disk ve süreç kesintisi testleri açık. GMD-16: gerçek dışlanan kanal listesi ve bot tespiti olmadığı UI/CSV/Markdown notlarında. Özel/boş filtre testi, gerçek GUI ve CI bekliyor. Mevcut testler silinmedi; yeni değişikliklerin başarılı olduğu henüz iddia edilmiyor.

### Doğrulama kaydı
cfcc829: 49740359657 Windows job 153227321590, 40 kütüphane + 7 entegrasyon testi başarılı; Python 12/12. Özgün metrik fixture geçti, geçici mutasyon aynı assertion ile başarısız oldu ve CI bunu doğruladı. GMD-12'nin bilinen mutasyon kabulü doğrulandı, diğer parser/taşıyıcı fixture'ları açık. 4776422 değişiklikleri henüz CI sonucunu bekliyor. Markdown kaçışındaki gereksiz geçici string üretimi kaldırıldı; hiçbir beklenti değiştirilmedi.

## Değişiklik 5
bfeb500 CI 49740862270 başarılı: 46 kütüphane, 7 entegrasyon, Python 12, mutasyon ve Windows paket kontrolü. GMD-13: Windows x64 VC++ runtime gereksinimi, resmi Microsoft bağlantısı, derleyici/runner izi; CI Rust 1.100.1 ve action commitleri sabitlendi, runner işletim sistemi etiketi sabitlendi (runner imajı içeriği yine güncellenebilir). Bit eşitliği veya fiziksel Windows kabulü iddia edilmez. GMD-14: PR/Python kaynak tetikleri, bağımsız strict fmt ve Clippy kapısı, geçici salt okunur rustfmt kaynak çıktısı (CI başarısız formatı başarı saymaz). Yerelde rustfmt/cargo yok; GitHub Actions ile gerçek format çıktısı alınır, ayrı format commit'i ve Clippy düzeltmeleri sonraki aşamada. Mutasyon harness aynı ifadeyi boşluklardan bağımsız bulur, assertion değişmedi. GMD-17: lock ters bağımlılıkları ve bakım planı DEPENDENCY_REVIEW.md, RustSec tarama iş akışı, Windows cargo tree. Sonuçları bekleniyor; üç uyarının giderildiği iddia edilmez. Tüm 17 bulguda çalışma başlatıldı, hiçbiri dış kabul olmadan tamamen kapatılmadı.

## Değişiklik 6
874bd22 kalite işi 153233793312: fmt ve Clippy başarısız. Gerçek rustfmt çıktısı 16 Rust dosyası için logdan eksiksiz alındı; 3 somut Clippy hatası düzeltildi: büyük Fetch enum varyantı Box, gereksiz vec yerine dizi, test ayar kurucusunda alanları doğrudan başlatma. Test beklentileri korunur. Yeni CI geçmeden kalite bulgusu kapatılmaz. Windows cargo tree: paste Windows hedefinde yok; chrono doğrudan, ttf-parser owned_ttf_parser → ab_glyph → epaint → egui zincirinde. Bağımlılık taraması ve yeni CI bekleniyor.

## Değişiklik 7
RustSec cargo-audit v0.23.0, job 153233793105 / run 49742358178: 406 kilitli bağımlılık ve 1651 danışma kaydı tarandı; işlem başarıyla çıktı, 3 bakım uyarısı (chrono, paste, ttf-parser) sürdü. Bu güvenlik garantisi değildir. GMD-05/12: Search Console kesinleşmiş tarih gruplu kontrolü site/dönem bazında önbelleğe alınır, günlük rapor aynı sonucu kullanır. Gerçek gözlenen gün sayısı ve aralık gösterilir, kontrol hatası/eksik gün belirsizlik olarak işaretlenir; trafik olmayan günlerin eksik veri olduğu iddia edilmez. SC parser→tablo→CSV/Markdown farklı değer fixture'ı eklendi. Google referansı: https://developers.google.com/webmaster-tools/v1/searchanalytics/query ve https://developers.google.com/webmaster-tools/v1/how-tos/search_analytics . Son kalite işi henüz tamamlanmamış; yeni testler henüz doğrulanmadı. Gerçek hesap, Windows, Excel ve bağımsız denetim açık.

## Değişiklik 8 — ikinci denetim adayı
689507f (49742673360) Windows, Python, strict fmt/Clippy ve mutasyon CI başarılı. ab656f0 (49743285525) yeni SC kapsamı ve çıktı fixture'ı nedeniyle fmt başarısız, Clippy başarılı; Windows sonucu bu kayıt sırasında henüz tamamlanmadı. Bu commit yalnız gerçek rustfmt çıktısını uygular ve bu kaydı ekler; hesaplama ve test assertion'larına dokunulmadı. Yeni SHA doğrulanmadan tüm kontroller geçti denmez. İkinci bağımsız denetim için önceki 17 bulgu, yeni değişiklikler ve açık fiziksel/gerçek hesap kabulü yeniden incelenmeli.

## İkinci bağımsız denetim — 3ecd402
Dot raporu: GMETRICS_DESK_RUST_IKINCI_BAGIMSIZ_DENETIM.md.txt. 55 Rust/12 Python, strict fmt/Clippy, paket ve ilk mutasyon doğrulandı. Test gevşetmesi kanıtı yok. GMD-10/14/16 tamamen çözüldü (raporun dar kabul kapsamı); diğer 14 ilk bulgu kısmi, fiziksel/gerçek hesap kabulü açık. Yeni beş bulgu:
| ID | Önem | Bulgu | Durum |
|---|---|---|---|
| GMD-18 | Yüksek | Yetki kısıtlı GA metriği sentetik sıfır | Uygulama, CI bekliyor |
| GMD-19 | Yüksek | Kısmi/belirsiz dönem yüzdesi | Uygulama, CI bekliyor |
| GMD-20 | Orta | GA tarih kırpılması metadata | Uygulama, CI bekliyor |
| GMD-21 | Orta | Kimliksiz tercih ve kayıt hatası | Açık |
| GMD-22 | Orta | RPM kapsam ret gerekçesi | Açık |

İkinci denetim düzeltme 1: metrik isimli yetki kısıtları, sayfalar boyunca birleştirme, UI/CSV/Markdown'da etkilenen hücre ve farkı boş bırakma. Çift GA döneminde kaynak metadata ortak olduğundan kısıtlar iki döneme güvenli olarak uygulanır; dönem bazında ayrı metadata uydurulmaz. Bilinen kısıt başka metrikleri maskelemez. Kısmi veya metadata/saat dilimi belirsiz dönemlerin yüzdesi boş; gözlenen ham değerler korunur. GA kırpılmış tarihleri saklanır, rapor genelinde kısmi kalite kapısı kapanır. Yeni aralık regresyonu ve ikinci mutasyon (1–7 yerine 2–8) eklendi; mevcut testler silinmedi. CI/format ve gerçek Google kabulü bekliyor. Google kaynak: https://developers.google.com/analytics/devguides/reporting/data/v1/rest/v1beta/ResponseMetaData . GMD-01/03/04/05/12 de ilgili, henüz kapanmadı.

## İkinci denetim düzeltme 2
07b88e1: Windows CI 49753774868 ve Python başarılı; strict Clippy başarılı, fmt başarısız. Gerçek rustfmt çıktısı uygulandı (önceki testler değişmedi). GMD-21: tema/çıktı yolu kimlikten bağımsız kullanıcı dizininde ui-preferences.json; ilk yazma hatası son kaydı değiştirmez, iki saniye sonra tekrar denenir; ayrı kimlik profili korunur. Dosya blokajı→başarılı yeniden yazma ve kimliksiz yükleme fixture'ı eklendi. GMD-22: RPM reddinin açık sebepleri (tüm hesap, URL-prefix, farklı domain, onay, kalite, tarih, zone, currency, GA tek/çok host/www) UI/rapor notlarında. Aynı tarih ve kapsam kapısı korunur, www alias otomatik kabul edilmez. Yeni testler/format bekleniyor; fiziksel Windows ve Google kabulü yok.

## İkinci denetim düzeltme 3
90a0fa6 CI 49754266980: Windows/Clippy E0382 (mapping taşındıktan sonra kullanıldı), fmt de başarısız; Python başarılı. Gerçek rustfmt çıktısı alındı, sahiplik hatası clone ile düzeltildi; önceki testler korunuyor. GMD-06/07/12: üretimdeki aynı HTTP retry döngüsü ayrıştırıldı, yerel TCP fixture ile 429→401→503→200, bearer yenileme geçişi, retry tavanı, uzun Retry-After, 403, 250 tavanı ve retry bekleyişinde iptal kontrol edilir. Gerçek Google veya in-flight Windows ölçümü değildir. GMD-08: kısmi salt okunur scope kabulü, açıkça verilmemiş servis listesi atlanır, bilinemeyen refresh scope için servis erişim yanıtı esas alınır; Python tokenı salt okunur, callback çift error reddi. Tek hizmet fixture'ı eklendi. Gerçek OAuth/kasa ve yenilenen yetki kabulü açık. Yeni CI ve format henüz doğrulanmadı.

## İkinci denetim düzeltme 4
987cda9 CI 49755454843: Windows 67 Rust (59+8), Python 12, iki mutasyon, release/self-test/paket başarılı; strict Clippy başarılı, format başarısız. Gerçek rustfmt çıktısı uygulandı. GMD-08: her servis isteğinde token yenilendikten sonra açık scope tekrar denetlenir; geri alınan bilinen izinle yeni istek gönderilmez. GMD-04/06: Search Console kaynak listesinde nesne/izin/site kimliği denetimi; diğer sayfalı listelerde bozuk liste öğeleri reddedilir; AdSense totalMatchedRows ile gerçek satır sayısı iki yönde karşılaştırılır (özet dahil). Google resmi şema kaynakları: https://developers.google.com/webmaster-tools/v1/sites/list ve https://developers.google.com/adsense/management/reference/rest/v2/ReportResult . Boş, hatalı, kırpılmış liste/rapor fixture'ları eklendi. Yeni CI bekleniyor. Gerçek hesap, kasa, fiziksel Windows ve bağımsız denetim açık. Bakım uyarıları giderilmiş değildir.

## İkinci denetim düzeltme 5
33dbf0b / CI 49756168777: Python ve strict Clippy başarılı, format başarısız; Windows testi adımı başarılı, bu kayıt sırasında paket işi henüz tamamlanmadı. Gerçek rustfmt çıktısı uygulandı. GMD-01/03/04/05/12: günlük GA (iki dönem ayrı), SC ve AdSense satır tarihleri istek aralığıyla; AdSense ayrıca gerçekleşen aralıkla doğrulanır. Aralık dışı tarih, ters gerçekleşen dönem ve fazla AdSense özet hücresi hata; yasal boş günler doldurulmaz. Negatif fixture eklendi, önceki testler korunur. Resmi sözleşmeler: https://developers.google.com/adsense/management/reference/rest/v2/ReportResult ; https://developers.google.com/analytics/devguides/reporting/data/v1/rest/v1beta/RunReportResponse . Yeni CI bekleniyor; canlı veri doğruluğu iddiası yok.

## İkinci denetim düzeltme 6 — kabul matrisi
b0cad56 CI 49756534127: Windows 62 lib geçti, 1 eski HTTP fixture başarısız. Log 153280624300: kabul edilen socket nonblocking kalıp read_line'da Windows WSAEWOULDBLOCK 10035 verdi; beklenen 429 sonucu oluşmadı. Entegrasyon/release/mutasyon bu koşuda tamamlanmadı. Testin assertion'ları değiştirilmedi; kabul edilen socket blocking moda alındı, timeout korunuyor. OAuth loopback callback'inde de açık blocking modu ve timeout hatası kontrolü eklendi. Strict Clippy başarılı, fmt başarısız; gerçek rustfmt çıktısı uygulandı. İlk mutasyon harness artık özgün koşuda tam bir testin geçtiğini ayrıca doğruluyor. [THIRD_AUDIT_ACCEPTANCE.md](THIRD_AUDIT_ACCEPTANCE.md) 22 bulguyu ikinci denetim kararı, sonraki CI ve kalan kabulle eşler. Yeni SHA CI bekliyor; main değişmedi.
