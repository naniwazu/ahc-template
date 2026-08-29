// Beam search library by rhoo (https://qiita.com/rhoo/items/2f647e32f6ff2c6ee056)
// Source: https://github.com/rhoo19937/beam-search-library/blob/main/src/nop_hash.rs
// Copied via: https://github.com/naniwazu/ahc-template/blob/main/snippets/beam/nop_hash.rs

use std::collections::{HashMap,HashSet};
use core::hash::BuildHasherDefault;
use core::hash::Hasher;

#[derive(Default)]
pub struct NopHasher{
    hash:u64,
}
impl Hasher for NopHasher{
    fn write(&mut self,_:&[u8]){
        panic!();
    }

    #[inline]
    fn write_u64(&mut self,n:u64){
        self.hash=n;
    }

    #[inline]
    fn finish(&self)->u64{
        self.hash
    }
}

pub type NopHashMap<K,V>=HashMap<K,V,BuildHasherDefault<NopHasher>>;
pub type NopHashSet<V>=HashSet<V,BuildHasherDefault<NopHasher>>;