use crate::employee::*;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};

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

pub fn load_db() -> std::io::Result<Vec<Employee>> {
    let file = OpenOptions::new()
        .read(true)
        .create(true)
        .write(true)
        .open("employees.txt")?;
    let reader = BufReader::new(file);

    let mut employees: Vec<Employee> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let buffer: Vec<&str> = line.trim().split(',').collect();
        if buffer.len() == 5 {
            let id: i32 = buffer[0].parse().expect("Parsing failed");
            let name = buffer[1].trim().to_string();
            let age: u8 = buffer[2].parse().expect("Parsing failed");
            let department = buffer[3].trim().to_string();
            let salary: f64 = buffer[4].parse().expect("Parsing failed");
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
