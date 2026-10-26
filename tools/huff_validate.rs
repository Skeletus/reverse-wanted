extern crate nfsmw_formats;
use nfsmw_formats::{plain_tpk,texture,dxt};
fn main(){
let base=std::path::Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
let b=std::fs::read(base.join("GLOBAL/GLOBALB.BUN")).unwrap();
let ts=plain_tpk::parse(&b,texture::Limits::default()).unwrap();
println!("global_entries={} rgba_bytes={}",ts.len(),ts.iter().map(|t|t.rgba.len()).sum::<usize>());
let b=std::fs::read(base.join("CARS/BMWM3GTR/TEXTURES.BIN")).unwrap();
for entry in texture::parse(&b,texture::Limits::default()).unwrap(){
if let texture::Content::Decoded(t)=entry.content{let rgba=dxt::decode(t.format,t.width,t.height,&t.pixels).unwrap();println!("{:08x} {} {}x{} rgba={}",entry.key,t.name,t.width,t.height,rgba.len());}
}
for (path,keys) in [("CARS/BMWM3GTR/VINYLS.BIN",vec![0x57cb207c,0xbbe13e87]),("CARS/BMWM3GTR/PREVINYL.BIN",vec![0x05e28456,0xf48f929c,0xf48f929d])]{
 let b=std::fs::read(base.join(path)).unwrap();let ts=plain_tpk::parse_compressed_selected(&b,&keys,texture::Limits::default()).unwrap();
 for t in ts {println!("selected{:08x} {} {}x{} rgba={}",t.key,t.name,t.width,t.height,t.rgba.len());}
}
}
