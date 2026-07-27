use crate::{
    cruds::{add_employee, delete_employee, is_sorted, list_with_filter, update_employee},
    employee::Search,
    storage::load_db,
};
mod cruds;
mod dbQuery;
mod employee;
mod statistic;
mod storage;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut employees = load_db()?;
    add_employee(
        &mut employees,
        String::from("MED"),
        33,
        String::from("ISI"),
        2500.0,
    );
    add_employee(
        &mut employees,
        String::from("Hamza"),
        21,
        String::from("ST"),
        2550.0,
    );
    update_employee(
        3,
        (
            Some(String::from("ISRA")),
            Some(8),
            Some(String::from("MEDCINE")),
            Some(5000.0),
        ),
        &mut employees,
    );
    list_with_filter(
        &is_sorted(
            employees,
            employee::SortBy::Age,
            employee::SortedType::Descending,
        ),
        Search::None,
    );

    Ok(())
}
