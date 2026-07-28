use crate::interface::interface_pro;
mod cruds;
mod db_query;
mod employee;
mod interface;
mod parsing;
mod statistic;
mod storage;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = interface_pro();
    Ok(())
}
