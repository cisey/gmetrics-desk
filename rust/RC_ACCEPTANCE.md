# GMetrics Desk Rust — Windows kullanıcı kabul adayı

16 Aralık 2026. **Sabit kaynak commit:** `93e88f11bacf21fbc4cb617ccf7b92a412b7f3bd`. Bu bir kullanıcı kabul adayıdır; üretim onayı veya main merge değildir. Python main `39d577cefed31a5c91773e1a9761bf7d2d060ef5` değişmedi.

## Kanıtlar

- [Normal CI](https://github.com/cisey/gmetrics-desk/actions/runs/49768796679): Windows 84 Rust (76+8), Python 12, paket doğrulayıcı 5, dört hedefli mutasyon, 33/33 derlenmiş rapor tanımı, strict fmt ve Clippy, release ve self-test başarılı.
- [Windows x64 ZIP](https://github.com/cisey/gmetrics-desk/actions/runs/49768796679/artifacts/16984881241): 4.041.704 bayt, SHA256 `6db035e032cf7d633a4a660c406f92b028291ddc44fee1043b518e21ff40ded4`. Geliştirici ZIP'i gerçekten indirip yeniden hash etti; CRC ve kesin beş üye geçti. EXE 8.732.672 bayt, SHA256 `028f98c75388f212c5db6e95a1ecc1079e6ee23a586b63389e4da32a3d7bda5b`, iç manifestle aynı. PE x64 ve BUILD_COMMIT doğrulandı. ZIP'te kimlik dosyası yok.
- [İki temiz Windows derlemesi](https://github.com/cisey/gmetrics-desk/actions/runs/49768796596), [kanıt ZIP'i](https://github.com/cisey/gmetrics-desk/actions/runs/49768796596/artifacts/16985391831): 4 PE testi, iki clean release/self-test başarılı; her iki ham EXE SHA256 `0eaa96666137a58b35f1cf7d6a87dd61443869f583c106aabd48df41c24b4f45`. JSON kanıt ZIP'i 1813 bayt, dış SHA256 `92ba55e964dbe4f665b6aa285191b3f2ba451cfa54f494a1c6a47c02956c2485`, indirilen dosyada CRC/digest/eşitlik doğrulandı. Sıfır farklı bayt ve bölüm. **Kapsam aynı runner ve target dizini:** normal paketleme işi EXE'sinin hash'i ayrı temiz işten farklı, farklı iş/runner/target yolu arasında deterministik üretim kanıtlanmadı; nedeni kesinleştirilmedi. GMD-13 kısmi kalır.

## 24 önceki bulgunun kabul durumu

Üçüncü bağımsız denetim 33d7ac3 üzerinde dokuz özgül kod kusurunu kapattı. Aşağıdaki değerlendirme geliştirici kanıt güncellemesidir, yeni bağımsız denetim kararı değildir.

| ID | Durum | Son kabul veya kalan kanıt |
|---|---|---|
| GMD-01 | Bağımsız kod kapanışı | Gerçek ölçüm sıfırı, izin ve eksik veri panel karşılaştırması |
| GMD-02 | Kısmi | Gerçek mülk/site/account eşlemesi, çok host retleri |
| GMD-03 | Kısmi | Gerçek farklı saat dilimi/para birimi ve tamamlanmış dönem |
| GMD-04 | Kısmi | Yeni metadata, SC kapsamı ve AdSense şema testleri geçti; canlı API |
| GMD-05 | Kısmi | Trafiksiz gün ve final veri gözlemi, Bugün/Dün |
| GMD-06 | Kısmi | HTTP/401/403/429/503/JSON, sınır testli; gerçek kota ve SC sayfalama |
| GMD-07 | Kısmi | Bekleme ve in-flight iptal testli; fiziksel ağ gecikmesi |
| GMD-08 | Kısmi | Scope/refresh/vault fixture; gerçek iki hesap, izin iptali ve kasa |
| GMD-09 | Kısmi | CSV/MD kaçışı ve pipe korunması; gerçek Excel aç/kaydet/aç |
| GMD-10 | Bağımsız kod kapanışı | Fiziksel sıralama, CSV/MD sıra kontrolü |
| GMD-11 | Kısmi | Tercih yazma fixture; fiziksel restart, DPI, klavye, 50 bin satır |
| GMD-12 | Kısmi | 84 Rust, 12 Python, dört mutasyon, 33/33 tanım; canlı değerler |
| GMD-13 | Kısmi | Aynı ortam iki temiz derleme eşit; ayrı iş hash farklı, fiziksel GUI/runtime ve imza yok |
| GMD-14 | Bağımsız kod kapanışı | Strict CI yeşil; branch protection doğrulanmadı |
| GMD-15 | Kısmi | Atomik/no-clobber/rezerv adları/paket fixture; fiziksel disk/kilit |
| GMD-16 | Bağımsız kod kapanışı | Güncel mode/kanal notu; canlı filtre sonucu |
| GMD-17 | Kısmi | Üç bakım uyarısı açık; bağımlılık geçişi yapılmadı |
| GMD-18 | Bağımsız kod kapanışı | Gerçek kısıtlı GA mülkü |
| GMD-19 | Bağımsız kod kapanışı | Gerçek 4/7 ve 7/7 dönem |
| GMD-20 | Bağımsız kod kapanışı | Canlı kırpılma metadata |
| GMD-21 | Bağımsız kod kapanışı | Fiziksel tercih kalıcılığı |
| GMD-22 | Bağımsız kod kapanışı | Gerçek eşleme ret nedenleri |
| GMD-23 | Bağımsız kod kapanışı (4. denetim) | İlk yazma hatası/ikinci yazma/tek yenileme testli; gerçek kasa |
| GMD-24 | Bağımsız kod kapanışı (4. denetim) | Gerçek üretim page ingestion ve aggregation değişimi testi; canlı SC |

## Kullanıcı kabul sırası

1. İndirilen sabit ZIP'i ayrı klasöre çıkar; SHA256SUMS ve BUILD_COMMIT'i kontrol et. Güvenlik yazılımını kapatma.
2. Google hesabına bağlanmadan normal pencereyi aç; tema, çıktı yolu, DPI ve yeniden başlatma.
3. Kendi hesabınla yeni tarayıcı girişini dene; eski Python token'ını paylaşma. Kısmi scope ve hatırlama/silme kontrolü.
4. Aynı bitmiş dönem ve filtrelerde Python/Rust/Google panelinden 33 raporu kıyasla; boş hücreyi sıfır sanma. Kapsam, saat dilimi ve para birimini not et.
5. İptal, ağ kesintisi, CSV/MD, Excel ve çıktı dosyasının üzerine yazılmaması. Ayrıntılı [Windows test belgesi](WINDOWS_TEST.md).
6. Sonuçları geçti/kaldı/uygulanamadı şeklinde, commit ve hata bilgisiyle bildir. Token, kimlik JSON'u veya kişisel mali veriyi yükleme.

Yeni özellik ve rastgele bağımlılık güncellemesi bu kabul adayına eklenmez. Fiziksel testte bulunan hatalar ve açık bağımsız inceleme sonuçları hedefli biçimde düzeltilir. Üç bakım uyarısı [DEPENDENCY_REVIEW.md](DEPENDENCY_REVIEW.md) içinde ayrı tutulur. Main'e birleştirme ancak kullanıcı fiziksel kabulden sonra açıkça onay verirse yapılabilir.

## Dördüncü denetim sonucu — 27 bulgu

Dot'un [bağımsız karar özeti](FOURTH_AUDIT_DECISION.md): RC fiziksel kabule hazır, öncesinde zorunlu kod düzeltmesi yok. GMD-25/26/27 açık fakat engel değil. Kabulde mümkünse 50 bin satırlık CSV'nin dosya boyutunu ve arayüz tepkisini ölç; bilinmeyen/uyumsuz kapsamda boş değerleri doğrula. Ölçülemeyen test başarılı sayılmaz. Sabit RC değişmedi; yeni kod eklenmez. GMD-17 bakım borcu, gerçek Windows/Google/Excel kabulü ve kullanıcının açık onayı hâlâ ayrı şartlardır.
