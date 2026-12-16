use crate::{client::{GoogleClient,Resources},engine::{self,Selection,ReportResult}};
use std::{path::PathBuf,sync::mpsc::{self,Receiver,Sender},thread};
pub enum Command{Connect(PathBuf),Fetch(Selection),Disconnect}
pub enum Event{Connected(Resources),Report(ReportResult),Finished,Failed(String),Disconnected}
pub struct Worker{pub commands:Sender<Command>,pub events:Receiver<Event>}
impl Worker{
    pub fn start()->Self{
        let (commands,rx)=mpsc::channel();let (tx,events)=mpsc::channel();
        thread::spawn(move||{
            let mut client=None;
            for cmd in rx{
                match cmd{
                    Command::Connect(dir)=>{
                        client=None;
                        let result=GoogleClient::connect(&dir.join("client_secret.json"),Some(&dir.join("token.json"))).and_then(|mut c|{let resources=c.resources()?;client=Some(c);Ok(resources)});
                        if tx.send(match result{Ok(r)=>Event::Connected(r),Err(e)=>Event::Failed(e)}).is_err(){break;}
                    }
                    Command::Fetch(selection)=>{
                        if let Some(c)=client.as_mut(){
                            engine::fetch(c,&selection,|r|{let _=tx.send(Event::Report(r));});
                            if tx.send(Event::Finished).is_err(){break;}
                        }else if tx.send(Event::Failed("Önce Google hesabına bağlanın".into())).is_err(){break;}
                    }
                    Command::Disconnect=>{client=None;if tx.send(Event::Disconnected).is_err(){break;}}
                }
            }
        });
        Self{commands,events}
    }
}
