fn main() {
    let data = starrail_calc_lib::get_all_data().expect("game data should load");
    println!(
        "{}",
        serde_json::to_string_pretty(&data).expect("game data should serialize")
    );
}
