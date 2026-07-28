use crate::employee::{self, Employee};
use ordered_float::OrderedFloat;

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

pub fn highest_lowest(employees: &mut Vec<Employee>) -> (Option<f64>, Option<f64>) {
    employees.sort_by_key(|x| OrderedFloat(x.salary));
    (
        if let Some(highest) = employees.get(0) {
            Some(highest.salary)
        } else {
            None
        },
        if let Some(highest) = employees.get(employees.len() - 1) {
            Some(highest.salary)
        } else {
            None
        },
    )
}
