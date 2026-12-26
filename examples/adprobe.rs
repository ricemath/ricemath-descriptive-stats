//! probe
use ricemath_descriptive_stats::ecdf_tests::{anderson_darling_sf, anderson_darling_sf_at};
fn main(){ for &k in &[1usize,2,5,24,100,1000]{ for &x in &[0.05,0.49,2.0,10.0,30.0,100.0,300.0,700.0]{
 let p=anderson_darling_sf(x,k).unwrap();
 let b=anderson_darling_sf_at(x,k,0.05).map_err(|_|());
 let d=anderson_darling_sf_at(x,k,0.01).map_err(|_|());
 println!("{k} {x} p={p:e} c.05={b:?} c.01={d:?}");}}}
