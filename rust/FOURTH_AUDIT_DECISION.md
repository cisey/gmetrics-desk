# Dördüncü bağımsız denetim — karar ve takip

Bu belge, kullanıcının ilettiği `GMETRICS_DESK_RUST_DORDUNCU_BAGIMSIZ_DENETIM.md.txt` raporunun geliştirici tarafından hazırlanmış özetidir; özgün raporun yerini tutmaz.

- Denetlenen kaynak: `93e88f11bacf21fbc4cb617ccf7b92a412b7f3bd`
- Denetlenen dal ucu: `d20f30cfd5cf338b103bc158d91b4c410d4270aa`
- Python main: `39d577cefed31a5c91773e1a9761bf7d2d060ef5`
- **Karar: fiziksel Windows kullanıcı kabulüne hazır; kabul öncesi zorunlu kod düzeltmesi yok.** Canlı Google, gerçek Windows/Excel ve açık kullanıcı onayı olmadan main'e birleştirme yapılmaz.

## Bağımsız kanıt

Dot sabit Rust 1.100.1 ile izole HOME altında Linux'ta 84/84 Rust, 12/12 Python, 5/5 paket, 4/4 PE tanı, 33/33 derlenmiş tanım ve rustfmt kontrolünü çalıştırdı. Clippy, Windows release/self-test ve dört hedefli mutasyonu aynı SHA CI loglarından doğruladı. Gerçek Windows veya Google hesabı kullanılmadı. Testlerin atlandığı veya gevşetildiğine ilişkin kanıt bulunmadı.

Ek iki bağımsız mutasyon küçük denetim kabuğunda, gerçek quality.rs işlevi ile yapıldı: aggregation eşitliğini kaldırmak özgün ve bağımsız testleri düşürdü; dışlanan GA oturumunun erişim maskesini kaldırmak bağımsız RPM testini düşürdü. Baseline 8/8, mutant A 6/8, mutant B 7/8. Bunlar 84 stok testin tamamı değildir ve depoya yeni test olarak eklenmedi.

GMD-23 ve GMD-24 özgül kod kusurları bağımsız kapandı; gerçek Windows kasa/restart ve canlı SC kabulü sürüyor. Önceki GMD-01/10/14/16/18/19/20/21/22 kapanışlarının kapsamı korunur. Diğer bulgular için fiziksel veya teknik kalan şartlar RC_ACCEPTANCE ve AUDIT_TRACKER içinde izlenir.

## Yeni açık bulgular

| ID | Önem | Kanıt | Kabul sonrası iş |
|---|---|---|---|
| GMD-25 | Orta | core.rs:430–449, main.rs:397–424: CSV metadata her satırda tekrarlanıyor, GUI export senkron. 50 bin satır × 1 KiB yaklaşık 49 MiB ek veri hesabıdır, ölçülmüş donma değildir. | 50 bin satırlı CSV boyutu ve arayüz tepkisi ölç; gerekirse metadata yerleşimi ve ağır ihracı iyileştir. |
| GMD-26 | Orta | rust-reproducibility.yml:5,21–63 ve rust-check.yml: clean işindeki iki EXE kendi arasında eşit fakat dağıtılan EXE farklı; kaynak değişikliklerinin çoğu clean işini tetiklemiyor. | Aynı girdiler ve artifact zinciri ile dağıtımın ham eşitliğini ayrıca doğrula. Neden kesinleşmedi; yeniden üretilebilir dağıtım iddiası yok. |
| GMD-27 | Düşük | export.rs:184–187: sabit _direct_unassigned slug özel kanal listesinde yanıltıcı olabilir. Rapor içeriği gerçek listeyi gösteriyor. | Nötr slug ve özel filtre fixture'ı. |

Üç yeni bulgu fiziksel kabulün ön koşulu değildir. GMD-17 bakım uyarıları (chrono, paste, ttf-parser) açık; uyarıları bastırmak için rastgele bağımlılık güncellemesi yapılmaz.

## Sabit kabul paketi

- [RC CI](https://github.com/cisey/gmetrics-desk/actions/runs/49768796679)
- [Clean CI](https://github.com/cisey/gmetrics-desk/actions/runs/49768796596)
- [Windows ZIP, 16984881241](https://github.com/cisey/gmetrics-desk/actions/runs/49768796679/artifacts/16984881241)
- ZIP SHA256: 6db035e032cf7d633a4a660c406f92b028291ddc44fee1043b518e21ff40ded4
- EXE SHA256: 028f98c75388f212c5db6e95a1ecc1079e6ee23a586b63389e4da32a3d7bda5b
- İki temiz aynı ortam EXE SHA256: 0eaa96666137a58b35f1cf7d6a87dd61443869f583c106aabd48df41c24b4f45

Dot gerçek ZIP'leri indirdi, hash, CRC, beş üye, x64 GUI PE, commit ve manifest doğruladı. EXE imzasız; VCRUNTIME140.dll ihtiyacı var. Ayrı paketleme ve clean EXE hash'leri farklı, nedeni henüz bilinmiyor. Aynı runner içinde 0 farklı bayt sonucu geçerli, kapsam genişletilmez.

## Kabul kararı

Yeni kod/lock/linker değişikliği yapılmadan 93e88f1 ZIP'i sabit tutulur. [RC kabul planı](RC_ACCEPTANCE.md) ve [Windows testi](WINDOWS_TEST.md) uygulanır. Fiziksel testte önemli bir kusur çıkarsa hedefli düzeltme yapılır. 27 bulgunun hiçbiri silinmez; GMD-25/26/27 açık izlenir. Fiziksel kabul geçip birleştirilecek SHA kontrolleri yeşil ve kullanıcı açık onay verene kadar main korunur.
