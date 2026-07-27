//#[derive(Debug)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
// Struct
pub struct Employee {
    pub id: i32,
    pub name: String,
    pub age: u8,
    pub salary: f64,
    pub department: String,
}

// Enum for search types
pub enum Search {
    Id(i32),
    Name(String),
    Department(String),
    None,
}

pub enum SortBy {
    Id,
    Name,
    Department,
    Salary,
    Age,
    None,
}

pub enum SortedType {
    Ascending,
    Descending,
    None,
}
