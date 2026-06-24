# Website analytics
## Description 
This project is an analytics of 2 csv files writen in Rust.  The input CSV files are first sorted using external (k-way) merge sort: each file is split into chunks of up to 1,000,000 records, each chunk is sorted in memory and flushed to a temporary file, and the chunks are then merged using a binary heap, which guarantees O(N log N) time complexity with bounded memory usage regardless of input size.Once both day-1 and day-2 logs ar sorted by user ID, the analytics performs pass over the two sorted streams using peekable iterators. Because both inputs are already sorted, the comparison can advance through both files in lockstep without re-reading or re-sorting any data, identifying:
* new_page — users who visited at least one page on day 2 that they hadn't visited on day 1 (or who only appear on day 2 at all),
* both_days — users who appear in both day-1 and day-2 logs and revisited at least one page from day 1.

This ensures the entire pipeline — sorting and analytics combined — runs in O(N log N) overall, where N is the total number of log records across both days
## Installing dependencies and starting the program
### Linux/Mac os
1. Install rust if not installed 
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
2. Clone repo
```bash
git clone https://github.com/Archerymystery/Website_analytics.git
cd Website_analytics 
```
3. Run the program
```bash
cargo run -- day1.csv day2.csv
```
### Nix/Nixos
Download example data if you don't have one 
```bash
curl -o day1.csv https://raw.githubusercontent.com/Archerymystery/Website_analytics/refs/heads/main/day1.csv 
curl -o day2.csv https://raw.githubusercontent.com/Archerymystery/Website_analytics/refs/heads/main/day2.csv
```
If you are using Nix, you can run the program directly from GitHub without cloning:
```bash
nix run github:Archerymystery/Website_analytics -- day1.csv day2.csv 
```
### Windows
1. [Install rust](https://rust-lang.org/tools/install/)
2. Clone repo
```
git clone https://github.com/Archerymystery/Website_analytics.git
cd Website_analytics
```
3. Run the program
```
cargo run -- day1.csv day2.csv 
```

## Time Spent 
Around 2 hours of work + n hours of thinking about it 

