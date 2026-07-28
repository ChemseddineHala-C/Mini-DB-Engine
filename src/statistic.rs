use crate::employee::Employee;
use ordered_float::OrderedFloat;

// Counts the number of employees
pub fn count_employees(employees: &Vec<Employee>) -> usize {
    employees.len()
}

// Calculates the average salary
pub fn average_salary(employees: &Vec<Employee>) -> f64 {
    let mut average = 0.0;
    for employee in employees {
        average += employee.salary / employees.len() as f64;
    }
    average
}

// Finds the highest and lowest salary
pub fn highest_lowest(employees: &mut Vec<Employee>) -> (Option<f64>, Option<f64>) {
    employees.sort_by_key(|x| OrderedFloat(x.salary));
    (
        if let Some(lowest) = employees.get(0) {
            Some(lowest.salary)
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
