use nfsmw_formats::pack::Reader;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Seek, SeekFrom},
};

#[test]
fn random_access_aliases_and_corruption() {
    let dir = std::env::temp_dir().join(format!("rpk-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let first = vec![b'A'; 2048];
    let compressed = zstd::bulk::compress(&first, 1).unwrap();
    let c = crc32fast::hash(&first);
    let tail = b"xyz";
    let end = 4 + compressed.len();
    let index = serde_json::to_vec(&serde_json::json!({
        "size":4099,"files":{},
        "blocks":[[0,2048,4,compressed.len(),c],[2048,3,end,3,crc32fast::hash(tail)],
                  [2051,2048,4,compressed.len(),c]]
    }))
    .unwrap();
    let mut bytes = b"RPK1".to_vec();
    bytes.extend(&compressed);
    bytes.extend(tail);
    bytes.extend(&index);
    bytes.extend((index.len() as u32).to_le_bytes());
    bytes.extend(Sha256::digest(&index));
    let path = dir.join("good");
    fs::write(&path, &bytes).unwrap();
    let mut r = Reader::open(&path).unwrap();
    r.seek(SeekFrom::End(-2053)).unwrap();
    let mut data = [0; 7];
    r.read_exact(&mut data).unwrap();
    assert_eq!(&data, b"AAxyzAA");
    assert!(r.seek(SeekFrom::Start(4099)).is_ok());
    assert_eq!(r.read(&mut data).unwrap(), 0);
    assert!(r.seek(SeekFrom::Current(-4100)).is_err());
    drop(r);
    bytes[end] ^= 1;
    let bad = dir.join("payload");
    fs::write(&bad, &bytes).unwrap();
    assert!(Reader::open(&bad)
        .unwrap()
        .read_to_end(&mut vec![])
        .is_err());
    *bytes.last_mut().unwrap() ^= 1;
    let bad_index = dir.join("index");
    fs::write(&bad_index, &bytes).unwrap();
    assert!(Reader::open(&bad_index).is_err());
    for p in [path, bad, bad_index] {
        fs::remove_file(p).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
