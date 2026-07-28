use crate::employee::*;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

// Saves the database to the file
pub fn save_db(employees: Vec<Employee>) -> std::io::Result<()> {
    let file = File::create("employees.txt")?;
    let mut writer = BufWriter::new(file);
    for employee in employees {
        writeln!(
            writer,
            "{:05},{:^30},{:^2},{:^20},{:^8.2}",
            employee.id,
            employee.name.to_lowercase(),
            employee.age,
            employee.department.to_lowercase(),
            employee.salary
        )?;
    }
    Ok(())
}

// Loads the database from the file
pub fn load_db() -> std::io::Result<Vec<Employee>> {
    let file = File::open("employees.txt")?;
    let reader = BufReader::new(file);

    let mut employees: Vec<Employee> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let buffer: Vec<&str> = line.trim().split(',').collect();
        if buffer.len() == 5 {
            let id: i32 = match buffer[0].trim().parse() {
                Ok(value) => value,
                Err(_) => {
                    eprintln!("Skipping malformed row: {line}");
                    continue;
                }
            };
            let name = buffer[1].trim().to_string();
            let age: u8 = match buffer[2].trim().parse() {
                Ok(value) => value,
                Err(_) => {
                    eprintln!("Skipping malformed row: {line}");
                    continue;
                }
            };
            let department = buffer[3].trim().to_string();
            let salary: f64 = match buffer[4].trim().parse() {
                Ok(value) => value,
                Err(_) => {
                    eprintln!("Skipping malformed row: {line}");
                    continue;
                }
            };
            employees.push(Employee {
                id,
                name,
                age,
                salary,
                department,
            });
        } else {
            continue;
        }
    }

    Ok(employees)
}
