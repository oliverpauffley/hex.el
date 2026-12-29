use num_traits::{Num, Pow, Signed};
use std::fmt::{Debug, Display};
use std::iter::{Product, Sum};

mod private {
    pub trait Sealed {}
    impl Sealed for i32 {}
    impl Sealed for f64 {}
}

pub trait Number:
    private::Sealed
    + Signed
    + Copy
    + PartialOrd
    + Debug
    + Display
    + Sum
    + Product
    + Num
    + Into<f64>
    + From<i32>
{
}

impl Number for i32 {}
impl Number for f64 {}
