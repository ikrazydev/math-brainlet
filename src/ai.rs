use crate::sample::Sample;

pub trait Strategy {
    fn name(&self) -> &str;

    // prediction + confidence
    fn predict(&self, a: i32, b: i32) -> (i32, f32);

    fn learn(&mut self, sample: &Sample, reward: f32);
}

pub struct Brainlet {

}
