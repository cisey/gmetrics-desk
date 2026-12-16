//! Report execution, with an isolated cache per fetch.
use crate::{client::GoogleClient,core::{self,Cell,Column,Kind,Range,Rows,Table},reports::{Report,Source,REPORTS}};
// Transport abstraction lets the report engine be tested without accounts or network.
pub trait ReportApi{
    fn ga(&mut self,prop:&str,r:&Report,range:Range,prev:Option<Range>,mode:u8,channels:&[String])->Result<(Rows,Option<Rows>),String>;
    fn sc(&mut self,site:&str,r:&Report,range:Range)->Result<Rows,String>;
    fn ads(&mut self,account:&str,site:Option<&str>,r:&Report,range:Range)->Result<Rows,String>;
}
impl ReportApi for GoogleClient{
    fn ga(&mut self,p:&str,r:&Report,d:Range,v:Option<Range>,m:u8,c:&[String])->Result<(Rows,Option<Rows>),String>{GoogleClient::ga(self,p,r,d,v,m,c)}
    fn sc(&mut self,s:&str,r:&Report,d:Range)->Result<Rows,String>{GoogleClient::sc(self,s,r,d)}
    fn ads(&mut self,a:&str,s:Option<&str>,r:&Report,d:Range)->Result<Rows,String>{GoogleClient::ads(self,a,s,r,d)}
}
#[derive(Clone,Debug)]
pub struct Selection{pub property:Option<String>,pub site:Option<String>,pub account:Option<String>,pub ad_site:Option<String>,pub range:Range,pub previous:Option<Range>,pub mode:u8,pub channels:Vec<String>}
pub struct ReportResult{pub report:Report,pub result:Result<Table,String>}
#[derive(Default)]
struct Cache{split:Option<(Rows,Rows)>,ad_daily:Option<Rows>}
fn metric(name:&str)->(&str,Kind){
    use Kind::*;
    match name{
        "activeUsers"=>("Kullanıcı",Int),"newUsers"=>("Yeni kullanıcı",Int),"sessions"=>("Oturum",Int),"engagedSessions"=>("Etkileşimli oturum",Int),"screenPageViews"=>("Görüntüleme",Int),"screenPageViewsPerSession"=>("Oturum başı görüntüleme",Float),"averageSessionDuration"=>("Ort. oturum süresi",Duration),"engagementRate"=>("Etkileşim oranı",Percent),"bounceRate"=>("Hemen çıkma",Percent),"eventCount"=>("Olay sayısı",Int),"totalAdRevenue"=>("Reklam geliri",Money),"publisherAdImpressions"=>("Reklam gösterimi",Int),"publisherAdClicks"=>("Reklam tıklaması",Int),
        "clicks"|"CLICKS"=>("Tıklama",Int),"impressions"|"IMPRESSIONS"=>("Gösterim",Int),"ctr"=>("TO (CTR)",Percent),"position"=>("Ort. sıra",Position),"ESTIMATED_EARNINGS"=>("Kazanç",Money),"PAGE_VIEWS"=>("Sayfa görüntüleme",Int),"PAGE_VIEWS_RPM"=>("Sayfa RPM",Money),"COST_PER_CLICK"=>("TBM",Money),"PAGE_VIEWS_CTR"=>("Sayfa TO",Percent),_=> (name,Float)
    }
}
fn dimension(name:&str)->&str{match name{"pageTitle"=>"Sayfa başlığı","pagePath"=>"Sayfa yolu","landingPage"=>"Giriş sayfası","sessionDefaultChannelGroup"=>"Kanal","sessionSource"=>"Kaynak","sessionMedium"=>"Ortam","country"|"COUNTRY_NAME"=>"Ülke","city"=>"Şehir","device"|"deviceCategory"=>"Cihaz","browser"=>"Tarayıcı","operatingSystem"=>"İşletim sistemi","newVsReturning"=>"Kullanıcı türü","date"|"DATE"=>"Tarih","hour"=>"Saat","dayOfWeekName"=>"Gün","eventName"=>"Olay","query"=>"Sorgu","page"=>"Sayfa","PLATFORM_TYPE_NAME"=>"Platform","AD_UNIT_NAME"=>"Reklam birimi","OWNED_SITE_DOMAIN_NAME"=>"Site",_=>name}}
fn col(s:&str,k:Kind)->Column{Column{label:s.into(),kind:k}}
fn split_daily_table(clean:&Rows,bot:&Rows)->Table{
    let keys:std::collections::BTreeSet<_>=clean.keys().chain(bot.keys()).cloned().collect();
    Table{cols:vec![col("Tarih",Kind::Text),col("Temiz oturum",Kind::Int),col("Temiz etkileşimli",Kind::Int),col("Şüpheli oturum",Kind::Int),col("Şüpheli etkileşimli",Kind::Int)],
        rows:keys.into_iter().filter_map(|k|Some(vec![Cell::Text(k.first()?.clone()),core::metric_cell(clean,&k,0,Kind::Int),core::metric_cell(clean,&k,1,Kind::Int),core::metric_cell(bot,&k,0,Kind::Int),core::metric_cell(bot,&k,1,Kind::Int)])).collect(),..Default::default()}
}
fn split_summary_table(r:&Report,all:&Rows,clean:&Rows,bot:&Rows,prev:Option<&Rows>)->Table{
    let mut t=Table{cols:vec![col("Metrik",Kind::Text),col("Temiz",Kind::Text),col("Şüpheli (Direct/Unassigned)",Kind::Text),col("Toplam",Kind::Text)],..Default::default()};
    if prev.is_some(){t.cols.extend([col("Temiz (önceki dönem)",Kind::Text),col("Temiz değişim",Kind::Delta)]);}
    for (i,m) in r.metrics.iter().enumerate(){let (label,k)=metric(m);let c=core::metric_cell(clean,&[],i,k);
        let mut row=vec![Cell::Text(label.into()),core::display_cell(&c,k),core::display_cell(&core::metric_cell(bot,&[],i,k),k),core::display_cell(&core::metric_cell(all,&[],i,k),k)];
        if let Some(p)=prev{let p=core::metric_cell(p,&[],i,k);row.extend([core::display_cell(&p,k),core::cell_delta(&c,&p)]);}
        t.rows.push(row);t.row_invert.push(matches!(label,"Hemen çıkma"|"Ort. sıra"));
    }
    t
}
fn get_split(client:&mut impl ReportApi,s:&Selection,cache:&mut Cache)->Result<(),String>{
    if cache.split.is_none(){let prop=s.property.as_deref().ok_or("GA4 mülkü seçilmedi")?;
        let r=REPORTS.iter().find(|r|r.special==Some("split_daily")).ok_or("Günlük rapor tanımı yok")?;
        let (c,_)=client.ga(prop,r,s.range,None,1,&s.channels)?;
        let (b,_)=client.ga(prop,r,s.range,None,2,&s.channels)?;cache.split=Some((c,b));}
    Ok(())
}
fn get_ad_daily(client:&mut impl ReportApi,s:&Selection,cache:&mut Cache)->Result<(),String>{
    if cache.ad_daily.is_none(){let account=s.account.as_deref().ok_or("AdSense hesabı seçilmedi")?;
        let r=REPORTS.iter().find(|r|r.source==Source::Ads&&r.dims==["DATE"]).ok_or("AdSense günlük rapor tanımı yok")?;
        cache.ad_daily=Some(client.ads(account,s.ad_site.as_deref(),r,s.range)?);}
    Ok(())
}
fn execute(client:&mut impl ReportApi,r:&Report,s:&Selection,cache:&mut Cache)->Result<Table,String>{
    let prev=if r.compare{s.previous}else{None};
    let labels:Vec<_>=r.dims.iter().map(|d|dimension(d)).collect();
    let specs:Vec<_>=r.metrics.iter().map(|m|metric(m)).collect();
    let (c,p)=match r.source{
        Source::Ga=>{
            let prop=s.property.as_deref().ok_or("GA4 mülkü seçilmedi")?;
            match r.special{
                Some("split_daily")=>{get_split(client,s,cache)?;let (c,b)=cache.split.as_ref().ok_or("Günlük veri yok")?;return Ok(split_daily_table(c,b));}
                Some("split_summary")=>{let (all,_)=client.ga(prop,r,s.range,None,0,&s.channels)?;let (c,p)=client.ga(prop,r,s.range,prev,1,&s.channels)?;let (b,_)=client.ga(prop,r,s.range,None,2,&s.channels)?;return Ok(split_summary_table(r,&all,&c,&b,p.as_ref()));}
                _=>client.ga(prop,r,s.range,prev,s.mode,&s.channels)?
            }
        }
        Source::Search=>{let site=s.site.as_deref().ok_or("Search Console sitesi seçilmedi")?;let c=client.sc(site,r,s.range)?;let p=prev.map(|p|client.sc(site,r,p)).transpose()?;(c,p)}
        Source::Ads=>{let acct=s.account.as_deref().ok_or("AdSense hesabı seçilmedi")?;
            let c=if r.dims==["DATE"]{get_ad_daily(client,s,cache)?;cache.ad_daily.clone().ok_or("Günlük AdSense verisi yok")?}else{client.ads(acct,s.ad_site.as_deref(),r,s.range)?};
            let p=prev.map(|p|client.ads(acct,s.ad_site.as_deref(),r,p)).transpose()?;(c,p)}
        Source::Combined=>{get_split(client,s,cache)?;get_ad_daily(client,s,cache)?;let (c,b)=cache.split.as_ref().ok_or("GA4 günlük veri yok")?;return Ok(core::combined(c,b,cache.ad_daily.as_ref().ok_or("AdSense günlük veri yok")?));}
    };
    Ok(core::compose(&labels,&specs,&c,p.as_ref(),r.order_dim))
}
pub fn fetch(client:&mut impl ReportApi,s:&Selection,mut should_cancel:impl FnMut()->bool,mut on_result:impl FnMut(ReportResult))->bool{
    let mut cache=Cache::default();
    for r in REPORTS.iter().filter(|r|match r.source{Source::Ga=>s.property.is_some(),Source::Search=>s.site.is_some(),Source::Ads=>s.account.is_some(),Source::Combined=>s.property.is_some()&&s.account.is_some()}){
        if should_cancel(){return false;}
        on_result(ReportResult{report:*r,result:execute(client,r,s,&mut cache)});
    }
    !should_cancel()
}
#[cfg(test)]
mod tests{use super::*;#[test]fn labels_complete(){for r in REPORTS{for d in r.dims{assert_ne!(dimension(d),*d);}for m in r.metrics{assert_ne!(metric(m).0,*m);}}}#[test]fn daily_split(){let k=vec!["2026-12-01".into()];let c=Rows::from([(k.clone(),vec![8.,3.])]);let b=Rows::from([(k,vec![2.,1.])]);assert_eq!(split_daily_table(&c,&b).rows[0][4],Cell::Number(1.));}}

#[cfg(test)]
mod integration{
    use super::*;
    use chrono::NaiveDate;
    #[derive(Default)]struct Fake{calls:Vec<(Source,String,u8,bool)>,fail_ga:bool}
    fn d(s:&str)->NaiveDate{NaiveDate::parse_from_str(s,"%Y-%m-%d").unwrap()}
    fn selection()->Selection{Selection{property:Some("properties/1".into()),site:Some("sc-domain:example.com".into()),account:Some("accounts/pub-1".into()),ad_site:Some("example.com".into()),range:(d("2026-12-01"),d("2026-12-07")),previous:Some((d("2026-11-24"),d("2026-11-30"))),mode:1,channels:vec!["Direct".into()]}}
    fn rows(r:&Report,range:Range,v:f64)->Rows{
        let key=r.dims.iter().map(|d|if matches!(*d,"date"|"DATE"){range.0.to_string()}else{"sample".into()}).collect();
        Rows::from([(key,vec![v;r.metrics.len()])])
    }
    impl ReportApi for Fake{
        fn ga(&mut self,_:&str,r:&Report,d:Range,p:Option<Range>,mode:u8,_:&[String])->Result<(Rows,Option<Rows>),String>{
            self.calls.push((Source::Ga,r.name.into(),mode,p.is_some()));
            if self.fail_ga{return Err("GA fixture failure".into());}
            let v=match mode{1=>200.,2=>50.,_=>250.};
            Ok((rows(r,d,v),p.map(|p|rows(r,p,100.))))
        }
        fn sc(&mut self,_:&str,r:&Report,d:Range)->Result<Rows,String>{self.calls.push((Source::Search,r.name.into(),0,false));Ok(rows(r,d,8.))}
        fn ads(&mut self,_:&str,site:Option<&str>,r:&Report,d:Range)->Result<Rows,String>{assert_eq!(site,Some("example.com"));self.calls.push((Source::Ads,r.name.into(),0,false));let mut out=rows(r,d,4.);for v in out.values_mut(){if v.len()>1{v[1]=300.;}}Ok(out)}
    }
    #[test]fn all_reports_and_cache(){
        let mut api=Fake::default();let mut results=vec![];
        assert!(fetch(&mut api,&selection(),||false,|r|results.push(r)));
        assert_eq!(results.len(),33);
        assert!(results.iter().all(|r|r.result.is_ok()));
        assert_eq!(api.calls.iter().filter(|(s,n,_,_)|*s==Source::Ga&&n=="Temiz / şüpheli günlük").count(),2);
        assert_eq!(api.calls.iter().filter(|(s,n,_,_)|*s==Source::Ads&&n=="Günlük").count(),1);
        let combo=results.iter().find(|r|r.report.source==Source::Combined).unwrap().result.as_ref().unwrap();
        assert_eq!(combo.rows[0],vec![Cell::Text("2026-12-01".into()),Cell::Number(200.),Cell::Number(50.),Cell::Number(300.),Cell::Number(4.),Cell::Number(20.)]);
        assert_eq!(api.calls.iter().filter(|(s,n,_,dual)|*s==Source::Ga&&n=="Özet"&&*dual).count(),1);
    }
    #[test]fn partial_failure_keeps_other_services(){
        let mut api=Fake{fail_ga:true,..Default::default()};let mut results=vec![];
        assert!(fetch(&mut api,&selection(),||false,|r|results.push(r)));
        assert_eq!(results.iter().filter(|r|r.result.is_err()).count(),20);
        assert_eq!(results.iter().filter(|r|r.result.is_ok()).count(),13);
    }
    #[test]fn selected_sources_only(){
        let mut s=selection();s.property=None;s.account=None;s.ad_site=None;
        let mut api=Fake::default();let mut results=vec![];
        assert!(fetch(&mut api,&s,||false,|r|results.push(r)));
        assert_eq!(results.len(),7);assert!(api.calls.iter().all(|c|c.0==Source::Search));
    }
    #[test]fn cancellation_on_last_report(){
        let mut api=Fake::default();let n=std::cell::Cell::new(0);
        assert!(!fetch(&mut api,&selection(),||n.get()>=33,|_|n.set(n.get()+1)));
        assert_eq!(n.get(),33);
    }
    #[test]fn cancellation_between_reports(){
        let mut api=Fake::default();let n=std::cell::Cell::new(0);
        assert!(!fetch(&mut api,&selection(),||n.get()>=3,|_|n.set(n.get()+1)));
        assert_eq!(n.get(),3);
    }
}

#[cfg(test)]
mod audit_regressions{
    use super::*;
    #[test]fn split_uses_each_distinct_metric_and_missing_side(){
        let day=vec!["2026-12-01".into()];
        let clean=Rows::from([(day.clone(),vec![111.,112.])]);
        let bot=Rows::from([(day.clone(),vec![211.,212.])]);
        assert_eq!(split_daily_table(&clean,&bot).rows[0],vec![Cell::Text(day[0].clone()),Cell::Number(111.),Cell::Number(112.),Cell::Number(211.),Cell::Number(212.)]);
        assert_eq!(split_daily_table(&clean,&Rows::new()).rows[0][3..], [Cell::Empty,Cell::Empty]);
    }
}
