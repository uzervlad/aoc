use std::{
	env,
	io::{stdin, stdout, Write},
	time::{Duration, Instant},
};

use aoc::{DayResolver, DayResult, DayResultValue, DaySolver};
use clap::Parser;
use colored::Colorize as _;
use reqwest::{blocking::ClientBuilder, header::HeaderMap};

fn submit_answer(year: u16, day: u8, level: u8, answer: DayResultValue) {
	if dotenvy::from_path(".env").is_err() {
		println!("{}", "Unable to read .env".bright_red());
		return;
	}

	let session = match env::var("AOC_SESSION") {
		Ok(session) => session,
		Err(_) => {
			println!("{}", "No session cookie provided in .env".bright_red());
			return;
		}
	};

	let Ok(client) = ClientBuilder::new()
		.default_headers({
			let mut headers = HeaderMap::new();
			headers.append("Cookie", format!("session={}", session).parse().unwrap());
			headers
		})
		.build()
	else {
		println!("{}", "Unable to create reqwest client".bright_red());
		return;
	};

	let params = [("level", level.to_string()), ("answer", answer.to_string())];

	let Ok(response) = client
		.post(format!(
			"https://adventofcode.com/{}/day/{}/answer",
			year, day
		))
		.form(&params)
		.send()
	else {
		println!("{}", "Unable to submit answer".bright_red());
		return;
	};

	let Ok(data) = response.text() else {
		println!("{}", "Unable to read response".bright_red());
		return;
	};

	if data.contains("not the right answer") {
		println!("{}", "Incorrect answer".bright_red());
		return;
	}
}

fn prompt_submit() -> bool {
	print!("Submit answer? [y/N] ");
	stdout().flush().unwrap();

	let mut input = String::new();
	let stdin = stdin();
	stdin.read_line(&mut input).unwrap();

	input.trim().to_lowercase() == "y"
}

fn get_day_resolver(year: u16) -> DayResolver {
	match year {
		2023 => aoc2023::get_day,
		2024 => aoc2024::get_day,
		2025 => aoc2025::get_day,
		2026 => aoc2026::get_day,
		_ => unreachable!(),
	}
}

#[derive(Parser)]
#[command()]
struct Cli {
	#[arg(required = true)]
	year: u16,
	#[arg(required = true)]
	day: u8,
	suffix: Option<String>,

	#[arg(long)]
	bench: bool,
	#[arg(long, default_value = "20")]
	runs: usize,
}

fn median_sorted(values: &[u128]) -> u128 {
	values[values.len() / 2]
}

struct BenchmarkResult {
	median: Duration,
	mad: Duration,
	p5: Duration,
	p98: Duration,
	maximum: Duration,
}

fn benchmark_values(mut runs: Vec<u128>) -> BenchmarkResult {
	runs.sort_unstable();
	let median = median_sorted(&runs);

	let mut deviations = runs
		.iter()
		.map(|run| run.abs_diff(median))
		.collect::<Vec<_>>();
	deviations.sort_unstable();

	let mad = median_sorted(&deviations);
	let last = runs.len() - 1;
	let p5 = runs[last * 5 / 100];
	let p98 = runs[last * 98 / 100];

	BenchmarkResult {
		median: Duration::from_nanos_u128(median),
		mad: Duration::from_nanos_u128(mad),
		p5: Duration::from_nanos_u128(p5),
		p98: Duration::from_nanos_u128(p98),
		maximum: Duration::from_nanos_u128(runs[last]),
	}
}

fn benchmark_part<F>(runner: F, input: &str, runs_count: usize)
where
	F: Fn(&str) -> DayResult,
{
	let mut runs = vec![];
	for _ in 0..runs_count {
		let start = Instant::now();
		let v = runner(&input);
		let elapsed = start.elapsed();

		let DayResult::Success(_) = v else {
			println!("{}", v);
			return;
		};

		runs.push(elapsed.as_nanos());
	}

	let BenchmarkResult {
		median,
		mad,
		p5,
		p98,
		maximum,
	} = benchmark_values(runs);

	println!("Median: {:?} | Max: {:?}", median, maximum);
	println!("MAD: {:?}", mad);
	println!("5th-98th percentile: {:?} to {:?}", p5, p98);
}

fn benchmark(solver: Box<dyn DaySolver>, input: &str, runs_count: usize) {
	println!("{}", format!("Running {} times", runs_count).bright_blue());

	println!("{}", "Part one:".bold().black().on_bright_white());
	benchmark_part(|i| solver.one(i), input, runs_count);

	println!("{}", "Part two:".bold().black().on_bright_white());
	benchmark_part(|i| solver.two(i), input, runs_count);
}

fn run(year: u16, day: u8, solver: Box<dyn DaySolver>, input: &str, submit: bool) {
	println!("{}", "Part one".bold());

	{
		let start = Instant::now();
		let one = solver.one(&input);
		let elapsed = start.elapsed();

		println!("{}", one);

		if let DayResult::Success(answer) = one {
			println!("{}", format!("Time: {:?}", elapsed).bright_blue());

			if submit && prompt_submit() {
				submit_answer(year, day, 1, answer);
			}
		}
	}

	println!("{}", "Part two".bold());

	{
		let start = Instant::now();
		let two = solver.two(&input);
		let elapsed = start.elapsed();

		println!("{}", two);

		if let DayResult::Success(answer) = two {
			println!("{}", format!("Time: {:?}", elapsed).bright_blue());

			if submit && prompt_submit() {
				submit_answer(year, day, 2, answer);
			}
		}
	}
}

fn main() {
	let args = Cli::parse();

	let resolver = get_day_resolver(args.year);

	let submit = args.suffix.is_none();
	let suffix = match args.suffix {
		Some(suffix) => format!(".{}", suffix),
		None => "".into(),
	};

	let filename = format!("inputs/{}/{}{}.txt", args.year, args.day, suffix);

	let input = match std::fs::read_to_string(filename) {
		Ok(input) => input,
		Err(_) => {
			println!("{}", "Unable to read input file".bright_red());
			return;
		}
	};

	if args.day > 25 {
		println!("{}", "Invalid day number".bright_red());
		return;
	}

	let solver = resolver(args.day);

	if args.bench {
		benchmark(solver, &input, args.runs);
	} else {
		run(args.year, args.day, solver, &input, submit);
	}
}
