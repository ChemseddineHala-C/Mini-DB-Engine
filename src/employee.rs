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
    Age(String, u8),
    Salary(String, f64),
    All,
}

// Enum for sort types
pub enum SortBy {
    Id,
    Name,
    Department,
    Salary,
    Age,
    None,
}

// Enum for sorted types
pub enum SortedType {
    Ascending,
    Descending,
    None,
}

// Enum for commands
pub enum Command {
    Insert(String, u8, String, f64),
    Update(i32, Option<String>, Option<u8>, Option<String>, Option<f64>),
    Delete(i32),
    List(Vec<Search>, SortBy, SortedType),
    Count,
    Average,
    HighestLowestSalary,
    None,
}
