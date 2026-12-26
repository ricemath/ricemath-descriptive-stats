//! probe
use ricemath_descriptive_stats::ecdf_tests::{anderson_darling_sf, anderson_darling_sf_at};
fn main(){ for &k in &[24usize,100,1000]{ for &x in &[10.0,20.0,30.0,60.0,100.0,150.0,300.0,700.0]{
 let p=anderson_darling_sf(x,k).unwrap();
 let a=anderson_darling_sf_at(x,k,0.2).map_err(|_|());
 let b=anderson_darling_sf_at(x,k,0.1).map_err(|_|());
 let d=anderson_darling_sf_at(x,k,0.05).map_err(|_|());
 println!("{k} {x} p={p:e} .2={a:?} .1={b:?} .05={d:?}");}}}
