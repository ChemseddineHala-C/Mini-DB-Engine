use crate::employee::{self, Employee};

pub fn count_employees(employees: &Vec<Employee>) -> usize {
    employees.len()
}

pub fn average_salary(employees: &Vec<Employee>) -> f64 {
    let mut average = 0.0;
    for employee in employees {
        average += employee.salary / employees.len() as f64;
    }
    average
}

// pub fn highest_lowest(employees: &Vec<Employee>) -> (Option<f64>,Option<f64>){
//     let employees_tmp = employees.clone();
//     employees_tmp.sort_by_key(|x| OrderedFloat(x.salary));
//     Some((employees_tmp.get(0),employees_tmp.get(employees_tmp.len()-1)))
// }
