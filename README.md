# Mini-DB-Engine

Mini-DB-Engine is a first-level Rust practice project where I applied basic Rust concepts while exploring core database ideas.

## Purpose

I built this project to test myself at the beginning of my Rust journey and understand how a simple database engine works internally.

## Main Ideas

- File-based data storage
- Basic indexing concept
- CRUD operations (Create, Read, Update, Delete)
- Learning systems thinking through a small DB engine

## Project Note

This is an educational project focused on learning and experimentation, not production use.

---

## Setup & Run

### Requirements
- Rust
- Cargo

### Run the project
```bash
cargo run
```

---

## Command Syntax Guide

## General Syntax Rules

1. No semicolon at the end of commands.
2. `employees` keyword is mandatory in all employee commands.
3. Values are comma-separated.
4. Empty fields are allowed in some commands and must stay empty (no spaces), like: `,,`
5. For comparison in `age` and `salary`, use: `symbol|value`
   - Allowed symbols: `<`, `>`, `<=`, `>=`, `=`
   - No space between symbol and value.
   - `|` is mandatory.
   - Example: `>|50`, `<=|4000`, `=|35`

---

## 1) Insert

### Syntax
`insert employees name,age,department,salary`

- 4 fields required (3 commas): `_,_,_,_`
- If one field is unknown, keep it empty.

### Valid examples
- `insert employees employee1,35,networking,4300.25`
- `insert employees employee2,29,it,3500`
- `insert employees employee3,,support,3000`
- `insert employees employee4,41,,5200`

### Anomalies (invalid)
- `insert employee1,35,networking,4300.25` (missing `employees`)
- `insert employees employee1,35,networking` (missing one field)
- `insert employees employee1,35,networking,4300.25,extra` (too many fields)

---

## 2) Update

### Syntax
`update employees id,name,age,department,salary`

- 5 total fields (4 commas): `_,_,_,_,_`
- `id` is mandatory.
- At least one field after `id` must be filled.
- Empty fields must remain empty.

### Valid examples
- `update employees 1,chemseddine,,,`
- `update employees 2,,36,,`
- `update employees 3,,,security,`
- `update employees 4,,,,5000`
- `update employees 5,alice,27,devops,6200`

### Anomalies (invalid)
- `update employees ,alice,,,` (missing id)
- `update employees 1,,,,` (nothing to update)
- `update employees 1,alice` (missing required field structure)
- `update employees 1,alice,,,5000,extra` (too many fields)

---

## 3) Delete

### Syntax
`delete employees id`

### Valid examples
- `delete employees 1`
- `delete employees 25`

### Anomalies (invalid)
- `delete employee 1` (must be `employees`)
- `delete employees` (missing id)
- `delete employees 1,2` (invalid id format)

---

## 4) Count Employees

### Syntax
`count employees`

### Valid example
- `count employees`

### Anomalies (invalid)
- `count employee` (must be `employees`)
- `count employees now` (extra token)

---

## 5) Average Salary

### Syntax
`average_salary employees`

### Valid example
- `average_salary employees`

### Anomalies (invalid)
- `average_salary employee` (must be `employees`)
- `average salary employees` (wrong command keyword)

---

## 6) Highest and Lowest Salary

### Syntax
`highest_lowest salary`

### Valid example
- `highest_lowest salary`

### Anomalies (invalid)
- `highest_lowest employees` (expected `salary`)
- `highest_lowest salary now` (extra token)

---

## 7) List Employees

### Base syntax
`list employees`

### Extended syntax
`list employees id,name,department,age,salary sort_by_field sort_order`

### Important notes
- Filtering is optional.
- Sorting is optional.
- In list filters:
  - `name` and `department` are filled with normal values.
  - `age` and `salary` must use `symbol|value`.
  - No space between symbol and value.
  - `|` is mandatory.
  - Example: `>|50`

### Valid examples
- `list employees`
- `list employees ,employee1,,,`
- `list employees 1,,networking,,`
- `list employees ,,,>=|30,`
- `list employees ,,,,<=|5000`
- `list employees ,employee1,,, age des`
- `list employees ,,,=|35, salary asc`
- `list employees ,,it,>|25,>=|3000 salary des`

### Anomalies (invalid)
- `list employee` (must be `employees`)
- `list employees ,,,>=30,` (missing `|`)
- `list employees ,,,>=| 30,` (space not allowed)
- `list employees ,,,,5000` (missing symbol and `|`)
- `list employees age des` (invalid filter structure)
- `list employees ,,,,<=|5000 unknown asc` (invalid sort field)
- `list employees ,,,<=|5000 salary descending` (use only `asc` or `des`)

---

## Quick Reference

- Insert: `insert employees name,age,department,salary`
- Update: `update employees id,name,age,department,salary`
- Delete: `delete employees id`
- Count: `count employees`
- Average salary: `average_salary employees`
- Highest/lowest salary: `highest_lowest salary`
- List: `list employees ...` (optional filters and optional sorting)
