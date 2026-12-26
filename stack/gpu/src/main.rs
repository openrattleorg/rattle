//! Run the vector_add kernel on one or more GPUs and compare each sum with the host's.

use gpu_core::{Arg, Launch, parts};
use std::io;
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "usage: gpu FILE.ptx [COUNT [DEVICE|@PORT ...]]
       gpu FILE.ptx --serve DEVICE PORT LIMIT";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("gpu: {error}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, PartialEq)]
enum Device {
    Local(u32),
    Remote(u16),
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let Some((path, args)) = args.split_first() else { return Err(USAGE.into()) };
    let ptx = std::fs::read_to_string(path)?;
    if args.first().map(String::as_str) == Some("--serve") {
        let [_, device, port, limit] = args else { return Err(USAGE.into()) };
        let device = device.parse()?;
        let limit = limit.parse()?;
        let listener = TcpListener::bind(("127.0.0.1", port.parse::<u16>()?))?;
        println!("listening on {}", listener.local_addr()?);
        let (stream, _) = listener.accept()?;
        // This process serves just one request. Socket timeouts cannot stop
        // a driver call if the coordinator goes away during a launch.
        std::thread::spawn(|| {
            std::thread::sleep(REQUEST_TIMEOUT);
            std::process::exit(124);
        });
        parts::serve(stream, limit, |a, b, out| {
            add(&ptx, device, a, b, out).map_err(io::Error::other)
        })?;
        return Ok(());
    }

    let count = args.first().map_or(Ok(1 << 20), |word| word.parse::<u32>())?;
    let mut devices = Vec::new();
    for word in args.iter().skip(1) {
        let device = match word.strip_prefix('@') {
            Some(port) => Device::Remote(port.parse()?),
            None => Device::Local(word.parse()?),
        };
        if devices.contains(&device) {
            return Err(format!("duplicate device: {word}").into());
        }
        devices.push(device);
    }
    if devices.is_empty() {
        devices.push(Device::Local(0));
    }

    check_sums(&ptx, count, &devices)?;
    println!("{count} sums as the host's");
    Ok(())
}

fn check_sums(ptx: &str, count: u32, devices: &[Device]) -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<f32> = (0..count).map(|i| i as f32).collect();
    let b: Vec<f32> = (0..count).map(|i| i as f32 * 0.25).collect();
    let mut got = vec![f32::NAN; a.len()];
    parts::distribute(devices, &mut got, |device, start, out| {
        let range = start..start + out.len();
        let (a, b) = (&a[range.clone()], &b[range]);
        let result = match device {
            Device::Local(number) => add(ptx, *number, a, b, out).map_err(io::Error::other),
            Device::Remote(port) => TcpStream::connect(("127.0.0.1", *port)).and_then(|stream| {
                stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
                stream.set_write_timeout(Some(REQUEST_TIMEOUT))?;
                parts::request(stream, start as u32, a, b, out)
            }),
        };
        result.map_err(|error| io::Error::other(format!("{device:?} at {start}: {error}")))
    })?;
    let wrong = got.iter().zip(a.iter().zip(&b)).filter(|(sum, (x, y))| sum.to_bits() != (**x + **y).to_bits());
    let wrong = wrong.count();
    if wrong > 0 {
        return Err(format!("{wrong} of {count} sums differ from the host's").into());
    }
    Ok(())
}

fn add(ptx: &str, device: u32, a: &[f32], b: &[f32], out: &mut [f32]) -> Result<(), gpu::Error> {
    let count = a.len() as u32;
    let gpu = gpu::Gpu::new(device)?;
    let module = gpu.load(ptx)?;
    let (left, right) = (gpu.buffer_from(a)?, gpu.buffer_from(b)?);
    let sums = gpu.buffer::<f32>(a.len())?;
    let (before, after) = (gpu.event()?, gpu.event()?);
    let stream = gpu.stream()?;
    stream.record(&before)?;
    if let Some(launch) = Launch::over(count, 256) {
        let arguments = [left.arg(), right.arg(), sums.arg(), Arg::U32(count)];
        stream.scope(|scope| {
            // SAFETY: vector_add reads and writes only the first count elements of these equal-length parts.
            unsafe { scope.launch(&module, "vector_add", &launch, &arguments) }
        })?;
    }
    stream.record(&after)?;
    after.synchronize()?;
    sums.read(out)?;
    println!("GPU {device} ({}): {count} sums in {:.3} ms", gpu.name()?, after.since(&before)?);
    Ok(())
}
