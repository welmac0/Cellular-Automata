
#[derive(Debug, Clone, Default)]
struct NumberWithUnit {
    unit: String,
    value: f64,
}
// Answer to question:
// No, bc string does not implement copy.

impl NumberWithUnit {

    fn unitless(value: f64) -> Self {
        NumberWithUnit {
            value,
            unit: String::new() // mandatory
        }
    }

    fn with_unit(value: f64, unit: String) -> Self {
        NumberWithUnit {
            value,
            unit,
        }
    }

    fn with_unit_from(other: Self, value: f64) -> Self {
        NumberWithUnit {
            value,
            unit: other.unit,
        }
    }

    fn add(self, other: Self) -> Self {
        if self.unit != other.unit {
            panic!("!!!Units do not match!!!");
        }

        let temp = other.value;
        NumberWithUnit::with_unit_from(other, temp + self.value)
    }

    fn mul(self, other: Self) -> Self {
        let temp_u = other.unit;
        let temp_v = other.value;
        let unit = if self.unit.is_empty() {
            temp_u
        } else if temp_u.is_empty() {
            self.unit
        } else {
            format!("{}*{}", self.unit, temp_u)
        };
        NumberWithUnit::with_unit(temp_v * self.value, unit)
    }

    fn div(self, other: Self) -> Self {
        let temp_u = other.unit;
        let temp_v = other.value;

        if temp_v == 0.0 {
            panic!("!!!Division by 0!!!");
        }
        let unit = if temp_u.is_empty() {
            self.unit
        } else if self.unit.is_empty() {
            format!("1/{}", temp_u)
        } else {
            format!("{}/{}", self.unit, temp_u)
        };
        NumberWithUnit::with_unit(self.value / temp_v, unit)
    }

    fn add_in_place(&mut self, other: &Self) {
        if self.unit != other.unit {
            panic!("!!!Units do not match!!!");
        }

        self.value += other.value;
    }

    fn mul_in_place(&mut self, other: &Self) {
        self.value *= other.value;
        if self.unit.is_empty() {
            self.unit = other.unit.clone();
        } else if !other.unit.is_empty() {
            self.unit = format!("{}*{}", self.unit, other.unit);
        }
    }

    fn div_in_place(&mut self, other: &Self) {
        if other.value == 0.0 {
            panic!("!!!Division by 0!!!");
        }

        self.value /= other.value;
        if !other.unit.is_empty() {
            if self.unit.is_empty() {
                self.unit = format!("1/{}", other.unit);
            } else {
                self.unit = format!("{}/{}", self.unit, other.unit);
            }
        }
    }

    fn mul_vals(values: &[NumberWithUnit]) -> NumberWithUnit { // &[xxx] - referencja niemodyfikujaca
        let mut acc = NumberWithUnit::unitless(1.0);
        for x in values {
            acc.mul_in_place(x);
        }

        acc
    }

    // consume
    fn mul_vals_vec(values: Vec<NumberWithUnit>) -> NumberWithUnit { // Vec ma staly rozmiar na stosie
        let mut acc = NumberWithUnit::unitless(1.0);
        for x in values {
            acc.mul_in_place(&x);
            // x umiera na koncu wywolania petli
        }
        // wektor tez umiera tutaj

        acc
    } 


}

struct DoubleString(String, String);

impl DoubleString {
    // String - vector
    // str - tekst jako ciag bajtow
    fn from_strs(str_1: &str, str_2: &str) -> Self {
        DoubleString(str_1.to_string(), str_2.to_string())
    }

    fn from_strings(str_1: &String, str_2: &String) -> Self {
        DoubleString(str_1.clone(), str_2.clone()) // musze zrobic clone
        // bo dostaje String skads inad i musze zrobic te same wartosci,
        // ale zeby byly moje a nie kradzione
    }

    fn show(&self) {
        println!("({}, {})", self.0, self.1);
    }
}


fn main() {
    // returning self
    let dist_a = NumberWithUnit::with_unit(20.0, String::from("km"));
    println!("with_unit: {dist_a:?}");
    let dist_b = NumberWithUnit::with_unit_from(dist_a, 30.0); // dist_a moved
    println!("with_unit_from: {dist_b:?}");
    let dist_c = NumberWithUnit::with_unit(40.0, String::from("km"));
    println!("with_unit: {dist_c:?}");

    let times = NumberWithUnit::unitless(4.0);
    println!("unitless: {times:?}");
    let velocity = NumberWithUnit::with_unit(170.0, String::from("kph"));
    println!("with_unit: {velocity:?}");

    let total_dist = dist_b.add(dist_c);
    let total_vel = velocity.mul(times);

    let estimated_time = total_dist.div(total_vel);
    println!("Estimated time: {}", estimated_time.value);    

    // in place
    let dist_a_1 = NumberWithUnit::with_unit(20.0, String::from("km"));
    let mut dist_b_1 = NumberWithUnit::with_unit_from(dist_a_1, 30.0); // dist_a moved
    let dist_c_1 = NumberWithUnit::with_unit(40.0, String::from("km"));

    let times_1 = NumberWithUnit::unitless(4.0);
    let mut velocity_1 = NumberWithUnit::with_unit(170.0, String::from("kph"));

    dist_b_1.add_in_place(&dist_c_1);
    velocity_1.mul_in_place(&times_1);

    dist_b_1.div_in_place(&velocity_1);
    println!("Estimated time: {}", dist_b_1.value);

    // 10
    let mut vec: Vec<NumberWithUnit> = vec![NumberWithUnit::unitless(2.0)];
    for i in 1..10 {
        vec.push(NumberWithUnit::unitless(10.0 * i as f64));
    }

    println!("Elements 3..6: {:?}", NumberWithUnit::mul_vals(&vec));
    println!("Elements 3..6: {:?}", NumberWithUnit::mul_vals(&vec));
    println!("Elements 3..6: {:?}", NumberWithUnit::mul_vals_vec(vec.clone())); // instead we'd lose it 
    println!("Elements 3..6: {:?}", NumberWithUnit::mul_vals_vec(vec));

    // 14
    let string: String = "Capital".to_string();
    let str: &str = "RefSmall"; // str_slice

    let ds_strs: DoubleString = DoubleString::from_strs(&string, str); // &String dziala bo rust to robi sam
    let ds_strings: DoubleString = DoubleString::from_strings(&string, &str.to_string()); // .to_string() tworzy nowy tymczasowy String, a kopia go pozycza

    ds_strs.show();
    ds_strings.show();
}
