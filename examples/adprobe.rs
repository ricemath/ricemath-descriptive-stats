//! probe
use ricemath_descriptive_stats::ecdf_tests::anderson_darling_sf_at;
fn main(){
 for &(x,k) in &[(0.49,24usize),(2.0,1),(2.0,24),(30.0,24),(30.0,1),(0.49,1)]{
  for &c in &[1e-8,1e-3,0.01,0.05,0.1,0.2,0.3,0.5,0.7,0.9]{
   println!("x={x} k={k} c={c} {:?}",anderson_darling_sf_at(x,k,c));
  }}
}
