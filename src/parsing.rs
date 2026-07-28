use crate::employee::*;

// Parses the arguments for the given command
fn parsing(args: Vec<&str>, command: &str) -> Command {
    match command {
        "insert" => {
            if args.len() == 3 {
                let values: Vec<&str> = args[2].split(",").collect();
                if values.len() == 4 {
                    let age: u8 = values[1].trim().parse().expect("Parsing failed");
                    let salary: f64 = values[3].trim().parse().expect("Parsing failed");
                    Command::Insert(values[0].to_string(), age, values[2].to_string(), salary)
                } else {
                    Command::None
                }
            } else {
                Command::None
            }
        }
        "update" => {
            if args.len() == 3 {
                let values: Vec<&str> = args[2].split(",").collect();
                if values.len() == 5 {
                    let id = values[0].trim().parse().expect("Parsing failed");
                    let name = if values[1].is_empty() {
                        None
                    } else {
                        Some(values[1].to_string())
                    };
                    let age: Option<u8> = if values[2].is_empty() {
                        None
                    } else {
                        Some(values[2].trim().parse().expect("Parsing failed"))
                    };
                    let department = if values[3].is_empty() {
                        None
                    } else {
                        Some(values[3].to_string())
                    };
                    let salary: Option<f64> = if values[4].is_empty() {
                        None
                    } else {
                        Some(values[4].trim().parse().expect("Parsing failed"))
                    };
                    Command::Update(id, name, age, department, salary)
                } else {
                    Command::None
                }
            } else {
                Command::None
            }
        }
        "delete" => {
            if args.len() == 3 {
                let id: i32 = args[2].trim().parse().expect("Parsing failed");
                Command::Delete(id)
            } else {
                Command::None
            }
        }
        "list" => {
            let mut filters: Vec<Search> = Vec::new();
            let mut sort_by = SortBy::None;
            let mut sorted_type = SortedType::None;
            if args.len() == 2 {
                Command::List(filters, SortBy::None, SortedType::None)
            } else if args.len() >= 2 {
                let values: Vec<&str> = args[2].split(",").collect();
                if values.len() == 5 {
                    if !values[0].is_empty() {
                        filters.push(Search::Id(
                            values[0].trim().parse().expect("Parsing failed"),
                        ));
                    };
                    if !values[1].is_empty() {
                        filters.push(Search::Name(values[1].trim().to_string()));
                    };
                    if !values[2].is_empty() {
                        filters.push(Search::Department(values[2].trim().to_string()))
                    };
                    if !values[3].is_empty() {
                        let operands: Vec<&str> = values[3].split("|").collect();
                        let value = operands[1].trim().parse().expect("Parsing failed");
                        filters.push(Search::Age(operands[0].trim().to_string(), value));
                    }
                    if !values[4].is_empty() {
                        let operands: Vec<&str> = values[4].split("|").collect();
                        let value = operands[1].trim().parse().expect("Parsing failed");
                        filters.push(Search::Salary(operands[0].trim().to_string(), value));
                    }
                }
                if args.len() > 3 {
                    sort_by = if args[3] == "id" {
                        SortBy::Id
                    } else if args[3] == "name" {
                        SortBy::Name
                    } else if args[3] == "age" {
                        SortBy::Age
                    } else if args[3] == "department" {
                        SortBy::Department
                    } else if args[3] == "salary" {
                        SortBy::Salary
                    } else {
                        SortBy::None
                    };
                }
                if args.len() > 4 {
                    sorted_type = if args[4] == "asc" {
                        SortedType::Ascending
                    } else if args[4] == "des" {
                        SortedType::Descending
                    } else {
                        SortedType::None
                    };
                }
                Command::List(filters, sort_by, sorted_type)
            } else {
                Command::None
            }
        }
        "count" => Command::Count,
        "average_salary" => Command::Average,
        "highest_lowest" => Command::HighestLowestSalary,
        _ => Command::None,
    }
}

// Fetches the command from the given vector of arguments
pub fn fetch_command(command: Vec<&str>) -> Command {
    if command.len() >= 2 {
        let tmp_command = &command;
        let (is_command_valid, first_commad) = is_valid_command(tmp_command[0]);
        let is_db_valid: bool = tmp_command[1] == "employees";
        if !is_command_valid || !is_db_valid {
            Command::None
        } else {
            parsing(command, first_commad)
        }
    } else {
        Command::None
    }
}

fn is_valid_command(command: &str) -> (bool, &str) {
    (
        command == "insert"
            || command == "delete"
            || command == "update"
            || command == "list"
            || command == "count"
            || command == "average_salary"
            || command == "highest_lowest",
        command,
    )
}
