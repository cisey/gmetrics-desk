# Üçüncü bağımsız denetim — kabul matrisi

Referanslar: ilk denetim 8e4d9fb, ikinci denetim 3ecd402 (Dot), Python main 39d577c. Bu belge geliştirici çalışma kaydıdır; bağımsız kapanış kararı değildir. İkinci denetimde yalnız GMD-10/14/16 dar kapsamda tamamen kapandı. Sonraki değişikliklerin aynı SHA CI sonucu ve bağımsız incelemesi ayrı tutulmalıdır.

| ID | İkinci denetim | Sonraki teknik çalışma/kanıt | Kalan kabul |
|---|---|---|---|
| GMD-01 | Kısmi | Yetki maskesi, gerçek sıfır, eksik dönem ve tarih kontrolleri; 07b88e1 59 Rust testi | Gerçek GA izinli/kısıtlı gelir, üç kaynak ve önceki dönem |
| GMD-02 | Kısmi | 987cda9 CI: açık eşleme ve ayrıntılı host retleri | www/çok host/URL-prefix ve farklı hesap gerçek kapsam |
| GMD-03 | Kısmi | Kısmi dönem ve bilinmeyen/uyuşmayan saat dilimi fark kapısı; GMD-20 | İki para birimi, gece yarısı, gerçek hesap ve kapsam |
| GMD-04 | Kısmi | 33dbf0b 69 test: kaynak şeması, AdSense toplam satır kontrolü; b0cad56 tarih/özet hücreleri | Yeni commit CI, canlı resmi yanıt şemaları ve 33 rapor |
| GMD-05 | Kısmi | SC final gözlenen günler, eksik dönem yüzde kapısı | Bugün/Dün, düşük trafik, kesinleşmiş aynı dönem |
| GMD-06 | Kısmi | 987cda9 gerçek loopback HTTP retry/401/429/503/403, bütçe, cache; b0cad56 Windows fixture WouldBlock | Fixture düzeltmesi yeniden CI; canlı kota ve sayfalama |
| GMD-07 | Kısmi | Retry bekleme iptali testli, son rapor kontrolü | In-flight blocking çağrı ve fiziksel Windows iptal gecikmesi |
| GMD-08 | Kısmi | Kısmi scope, yenileme sonrası izin kapısı, yeni hesap seçimi; callback socket modu düzeltmesi | Gerçek iki hesap, Windows Credential Manager ve eski Python dosyasının değişmemesi |
| GMD-09 | Kısmi | CSV geniş/görünmez formül öneki, Markdown kaçışı testleri | Excel aç/kaydet/aç ve görüntüleyici; mutlak koruma iddiası yok |
| GMD-10 | Dot kapalı | Sıralama aynı tablo üzerinde | Fiziksel GUI/CSV/MD karşılaştırması ve regresyon |
| GMD-11 | Kısmi | Bağımsız UI tercih dosyası, yazma hatasında yeniden deneme, 987cda9 CI | Fiziksel 100/150/200% DPI, klavye, 50 bin satır ölçümü |
| GMD-12 | Kısmi | İki özgül mutasyon yakalandı; gerçek HTTP fixture, yeni parser negatifleri | Aynı SHA, iki mutasyon; üçüncü bağımsız mutasyon; bütün raporların gerçek doğruluğu |
| GMD-13 | Kısmi | Aynı SHA paket/hash ilk iki denetimde doğrulandı, araç zinciri sabit | Son paket bağımsız SHA; temiz Windows ve iki temiz build |
| GMD-14 | Dot kapalı | Strict fmt ve Clippy kapısı korunuyor; son fmt başarısızlığı düzeltiliyor | Son SHA'da tüm işler yeşil; branch protection ayrıca doğrulanmadı |
| GMD-15 | Kısmi | Atomik no-clobber, izin listesi, sentetik yazma hatası | Gerçek disk dolması, dosya kilidi ve zorla kapatma |
| GMD-16 | Dot kapalı | Etkin filtre/kanal açıklaması | Özel/boş kanal regresyonu ve canlı çıktı |
| GMD-17 | Kısmi | RustSec 406 paket, üç bakım uyarısı; aynı lock | Sürdürülen alternatif ve regresyon; uyarılar hâlâ açık |
| GMD-18 | Yeni yüksek | İsimli kısıt maskesi, gerçek sıfır ve diğer sütunlar; 07b88e1 Windows CI | Bağımsız negatif ve gerçek izin testi |
| GMD-19 | Yeni yüksek | Kısmi/belirsiz karşılaştırma yüzdesi yok, ham sayılar korunur | 4/7, 7/7 gerçek veri ve önceki dönem |
| GMD-20 | Yeni orta | Tarih kırpılması metadata, RPM/fark kapısı | Gerçek GA kırpılma yanıtı ve bağımsız negatif |
| GMD-21 | Yeni orta | Kimliksiz tercih dosyası ve tekrar yazma, 987cda9 Windows testleri | Temiz fiziksel Windows yeniden başlatma |
| GMD-22 | Yeni orta | Kapsam ret sebepleri, www/alt alan/çok host testleri | Gerçek kullanıcı yapılandırması; alias otomatik eşdeğer sayılmaz |

## Kanıt ve son paket kabulü

- Tam SHA'ya ait Windows/Python/strict fmt/Clippy, iki mutasyon, release, EXE self-test ve paket izin listesi yeşil olmadan son sürüm için bütün CI başarılı denmez.
- 3ecd402 ikinci denetim sonucu: 55 Rust, 12 Python; 33 rapor tanımı eşleşti. Bu, 33 raporun canlı doğruluğu değildir.
- 987cda9: Windows 67 Rust, 12 Python, iki mutasyon ve Clippy başarılı; fmt başarısız. 33dbf0b: Windows 69 Rust, 12 Python, iki mutasyon ve Clippy başarılı; fmt başarısız.
- b0cad56: Windows 62 lib geçti, bir mevcut HTTP fixture başarısız (WouldBlock), entegrasyon/release çalıştırılmadı; Python ve Clippy başarılı, fmt başarısız. Bu hatayı test beklentisini gevşetmeden gidermek gerekir. Son düzeltme gerçek rustfmt çıktısı ve kabul edilen TCP bağlantısında blocking modudur.
- Fiziksel Windows, gerçek Google, Excel, gerçek kimlik kasası ve bit eşitliği bu ortamda doğrulanmadı. Kullanıcı kendi hesaplarıyla test eder; anahtar/token göndermemeli.
- Main'e merge yok; kullanıcının fiziksel kabulü ve açık onayı şart. Ücretli servis yok.

## Üçüncü denetim sonucu ve takip
9 özgül kod kusuru kapandı: 01,10,14,16,18,19,20,21,22. 13 kısmi, yeni 23/24 açık. GMD-23 kasa yazımı ve geçerli access, GMD-24 SC toplama kapsamı için üretim düzeltmesi ve yeni testler gönderildi; yeni CI bekleniyor. Dot'un iki yeni karşılaştırma mutasyonu CI kapsamına eklendi. Fiziksel Windows/Google/Excel kabulü zorunlu ve main korunur.

1b966ea Windows 76/76, Python 12/12, dört mutasyon ve Clippy başarılı; strict fmt başarısız. GMD-23/24 için ek regresyonlar, GMD-09/15 için çıktı bütünlüğü ve rezerv adları; yeni commit CI bekliyor. Üçüncü denetimin dokuz kapanış kararı korunuyor, yeni teknik düzeltmeler bağımsız kapanış sayılmadı.

800f227 / 49762650395: bütün CI yeşil, 78 Rust, 12 Python, dört mutasyon. GMD-23/24 yeni fixture'ları başarılı; bağımsız karar bekliyor. GMD-06/07/12 ek canlı loopback iptal ve terminal hata testleri, GMD-13 iki temiz Windows build kanıt işi eklendi. Yeni SHA sonuçları bekleniyor. GMD-17 üç bakım uyarısı hâlâ açık, fiziksel kabul yapılmadı.

6526895: kalite/Python ve Windows test/mutasyon adımları başarılı, release/temiz build sonucu bekleniyor. GMD-13/15 çevrimdışı paket doğrulayıcı, negatif test ve CI yayın öncesi gerçek klasör kontrolü eklendi. Hash/başlık kontrolü imza veya temiz fiziksel Windows kanıtı değildir. Yeni CI bekleniyor.

6526895: 80 Rust, 12 Python, 4 mutasyon ve tüm kalite/paket işleri başarılı. Yeni GA kalite şeması, AdSense başlık/özet hücresi, mode filtre açıklaması ve varsayılan Python reuse opt-in değişiklikleri için yeni CI bekleniyor. 24 bulgu izlenir; yeni teknik testler bağımsız kapanış değildir.

4e6ecc3 tüm CI başarılı, 80 Rust/12 Python/5 paket testi/4 mutasyon. 1e3bdd9 biçim düzeltmesi uygulandı. Derlenmiş 33 rapor tanımını Python referansıyla otomatik karşılaştıran CI kapısı eklendi; canlı değer doğruluğu ayrıdır. Yeni CI ve iki temiz build bekleniyor.

GMD-13: 6526895 iki temiz build ve self-test başarılı fakat SHA256 farklı (49763326823, artifact 16981937469); bit eşitliği sağlanmadı. PE bölüm/debug tanısı ve dört negatif/pozitif fixture eklendi. Sonraki iş sonucu bekleniyor. Bu bulgu kapatılmadı.

2282ad5: tüm normal CI yeşil, 84 Rust/12 Python/5 paket testi/4 mutasyon, 33/33 derlenmiş tanım. Ayrı temiz build tanısı 24 bayt farkı, eşit .text ve diğer bölüm hash'leri (yalnız .rdata farklı), COFF/debug zaman damgaları ve farklı PDB GUID gösteriyor. MSVC /Brepro ve göreli PDB ayarı eklendi; yeni gate ham eşitlik gerektirir, EXE değiştirilmez, başarısızlıkta kanıt korunur. Son SHA henüz doğrulanmadı; fiziksel kabul ayrı.

93e88f1: normal CI tümü yeşil ve aynı runner iki temiz EXE eşit. Paket ve kanıt ZIP'leri indirildi/hash doğrulandı. Ayrı normal paketleme işi farklı EXE hash'ine sahip; GMD-13 tam kapanmadı. Güncel 24 bulgu matrisi ve sabit aday [RC_ACCEPTANCE.md](RC_ACCEPTANCE.md). Yeni bağımsız kapanış iddiası yok.
