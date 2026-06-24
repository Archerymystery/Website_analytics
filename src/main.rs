use csv::{Reader, StringRecord, StringRecordsIter, Writer};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, HashSet},
    env,
    error::Error,
    fs::File,
    io::BufReader,
    iter::Peekable,
};

const MAX_CHANK: usize = 1000000;
struct HeapItem {
    key: i64,
    source_id: u64,
    record: StringRecord,
}

impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key
            .cmp(&other.key)
            .then_with(|| self.source_id.cmp(&other.source_id))
    }
}

impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.source_id == other.source_id
    }
}
impl Eq for HeapItem {}
fn process_batch(batch: &[csv::StringRecord], part: usize) -> Result<(), Box<dyn Error>> {
    let mut data = batch.to_vec();
    data.sort_by(|a, b| a.get(0).cmp(&b.get(0)));

    let file_name = format!("tmp_{part}.csv");
    let file = File::create(&file_name)?;
    let mut wtr = Writer::from_writer(file);

    for record in data {
        wtr.write_record(&record)?;
    }

    wtr.flush()?;
    Ok(())
}
fn sort_csv(filename: &str, filename_sorted: &str) -> Result<(), Box<dyn Error>> {
    let file = File::open(filename)?;
    let mut rdr = csv::Reader::from_reader(file);
    let header = rdr.headers()?.clone();
    let mut batch = Vec::with_capacity(MAX_CHANK);
    let mut part = 0;

    for result in rdr.records() {
        let record = result?;
        batch.push(record);

        if batch.len() == MAX_CHANK {
            process_batch(&batch, part)?;
            part += 1;
            batch.clear();
        }
    }
    if !batch.is_empty() {
        process_batch(&batch, part)?;
        part += 1
    }
    let mut readers: BTreeMap<u64, Reader<BufReader<File>>> = BTreeMap::new();
    let mut heap: BinaryHeap<Reverse<HeapItem>> = BinaryHeap::new();
    for part_n in 0..part {
        let file = File::open(format!("tmp_{part_n}.csv"))?;
        let buf = BufReader::new(file);
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(buf);
        let mut record = StringRecord::new();
        if reader.read_record(&mut record)? {
            let key: i64 = match record.get(0).unwrap_or("").trim().parse() {
                Ok(v) => v,
                Err(e) => {
                    eprintln!(
                        "part_{part_n}: Error '{}' ({e}), sikping ",
                        record.get(0).unwrap_or("")
                    );
                    continue;
                }
            };
            heap.push(Reverse(HeapItem {
                key,
                source_id: part_n as u64,
                record,
            }));
            readers.insert(part_n as u64, reader);
        } else {
            eprintln!("tmp_{part_n}: is empty");
        }
    }

    let file = File::create(filename_sorted)?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record(&header)?;
    while let Some(Reverse(item)) = heap.pop() {
        wtr.write_record(&item.record)?;

        let reader = readers.get_mut(&item.source_id).unwrap();
        let mut record = StringRecord::new();
        if reader.read_record(&mut record)? {
            if let Ok(key) = record.get(0).unwrap_or("").trim().parse::<i64>() {
                heap.push(Reverse(HeapItem {
                    key,
                    source_id: item.source_id,
                    record,
                }));
            } else {
                eprintln!("tmp_{}: skiping", item.source_id);
            }
        }
    }

    wtr.flush()?;
    for part_n in 0..part {
        let path = format!("tmp_{part_n}.csv");
        if let Err(e) = std::fs::remove_file(&path) {
            eprintln!("Error {path}: {e}");
        }
    }
    Ok(())
}
fn peek_id(iter: &mut Peekable<StringRecordsIter<'_, File>>) -> Option<u64> {
    iter.peek()
        .and_then(|r| r.as_ref().ok())
        .and_then(|r| r.get(0))
        .and_then(|s| s.parse::<u64>().ok())
}
fn analytics(
    filename_day1: &str,
    filename_day2: &str,
) -> Result<(Vec<u64>, Vec<u64>), Box<dyn Error>> {
    let file1 = File::open(filename_day1)?;
    let mut rdr1 = csv::Reader::from_reader(file1);
    let mut iter1 = rdr1.records().peekable();

    let file2 = File::open(filename_day2)?;
    let mut rdr2 = csv::Reader::from_reader(file2);
    let mut iter2 = rdr2.records().peekable();
    let mut new_page: Vec<u64> = Vec::new();
    let mut bouth_days: Vec<u64> = Vec::new();
    loop {
        let id1 = peek_id(&mut iter1);
        let id2 = peek_id(&mut iter2);
        match (id1, id2) {
            (None, Some(id2)) => {
                let user_id = id2;
                while peek_id(&mut iter2) == Some(user_id) {
                    if let Some(Ok(_rec)) = iter2.next()
                        && new_page.last() != Some(&user_id)
                    {
                        new_page.push(user_id);
                    }
                }
            }
            (None, _) => break,
            (Some(_), None) => break,
            (Some(id1), Some(id2)) => {
                if id1 == id2 {
                    let user_id = id1;
                    let mut pages_day1: HashSet<String> = HashSet::new();
                    while peek_id(&mut iter1) == Some(user_id) {
                        if let Some(Ok(rec)) = iter1.next()
                            && let Some(page) = rec.get(1)
                        {
                            pages_day1.insert(page.to_string());
                        }
                    }
                    while peek_id(&mut iter2) == Some(user_id) {
                        if let Some(Ok(rec)) = iter2.next()
                            && let Some(page) = rec.get(1)
                        {
                            if bouth_days.contains(&user_id) && new_page.contains(&user_id) {
                                break;
                            }
                            if !bouth_days.contains(&user_id)
                                && pages_day1.contains(page)
                                && bouth_days.last() != Some(&user_id)
                            {
                                bouth_days.push(user_id);
                            }
                            if !new_page.contains(&user_id)
                                && !pages_day1.contains(page)
                                && new_page.last() != Some(&user_id)
                            {
                                new_page.push(user_id);
                            }
                        }
                    }
                } else if id1 < id2 {
                    while peek_id(&mut iter1) == Some(id1) {
                        iter1.next();
                    }
                } else {
                    let user_id = id2;
                    while peek_id(&mut iter2) == Some(user_id) {
                        if let Some(Ok(_rec)) = iter2.next()
                            && new_page.last() != Some(&user_id)
                        {
                            new_page.push(user_id);
                        }
                    }
                }
            }
        }
    }
    Ok((new_page, bouth_days))
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <path-to-day1-csv> <path-to-day2-csv>", args[0]);
        std::process::exit(1);
    }
    let filename_day1 = &args[1];
    let filename_day2 = &args[2];

    let sorted1 = "temp_sorted1.csv";
    let sorted2 = "temp_sorted2.csv";
    sort_csv(filename_day1, sorted1)?;
    sort_csv(filename_day2, sorted2)?;
    let (new_page, bouth_days) = analytics(sorted1, sorted2)?;
    let _ = std::fs::remove_file(sorted1);
    let _ = std::fs::remove_file(sorted2);
    println!("New page: {:?}", new_page);
    println!("Both days: {:?}", bouth_days);
    Ok(())
}
