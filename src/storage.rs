mod employee;
use std::fs::File;
use std::io::{self, Write, BufEriter};
use employee::Employee;
pub mod storage {
    pub fn (employees:Vec<Employee>) -> std::io::Result<()> {
        let mut _file = File::create("employees.txt")?;
        let mut buffer = BufWriter::new(_file);
        for employee in employees {
            writeln!(buffer,"{:05},{:^30},{:02},{:^20},{:^10.2}",employes.id,employer.name,employee.age,employer.department,employee.salary)?;
        }
        Ok(())
    }

    pub fn load() -> std::io::Result<Vec<_>> {
        let mut _file = File::open("employees.txt")?;
        let mut reader = BufReader::new(_file);
        let mut employees:Vec<Employee> = Vec::new();
        for line in reader.lines(){
            let mut buffer = line?;
            let id = buffer.split(',')[0].trim().parse().execpt("Error of parsing");
            let name = buffer.split(',')[1].trim().to_String().clone();
            let age = buffer.split(',')[2].trim().parse().execpt("Error of parsing");
            let department = buffer.split(',')[3].trim().to_String().clone();
            let salary = buffer.split(',')[4].trim().parse().execpt("Error of parsing");
            employees.push(Employee{
                id,
                name,
                age,
                salary,
                department,
            });
        }
        Ok(employees)
    }
}
