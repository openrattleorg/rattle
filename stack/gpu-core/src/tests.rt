use super::*;

#[test]
fn a_launch_over_items_rounds_up_to_whole_blocks() {
    let launch = Launch::over(1000, 256).unwrap();
    assert_eq!((launch.grid, launch.block, launch.shared_bytes), (Dim3::line(4), Dim3::line(256), 0));
    assert_eq!(Launch::over(256, 256).unwrap().grid, Dim3::line(1));
    assert_eq!(Launch::over(u32::MAX, 1024).unwrap().grid, Dim3::line(4_194_304));
    // 4_294_968 blocks of 1000 threads are 704 threads more than 32 bits can number.
    assert_eq!(Launch::over(u32::MAX, 1000), None);
    assert_eq!(Launch::over(0, 256), None);
    assert_eq!(Launch::over(10, 0), None);
    assert_eq!(Launch::over(10, 1025), None);
}

#[test]
fn a_launch_is_checked() {
    let mut launch = Launch { grid: Dim3::plane(2, 3), block: Dim3::plane(32, 32), shared_bytes: 16 };
    assert_eq!(launch.check(), Ok(()));
    launch.block = Dim3::plane(32, 33);
    assert_eq!(launch.check(), Err(LaunchError::BlockTooLarge));
    launch.block = Dim3 { x: 1, y: 1, z: 65 };
    assert_eq!(launch.check(), Err(LaunchError::BlockTooLarge));
    launch.block = Dim3 { x: u32::MAX, y: u32::MAX, z: u32::MAX };
    assert_eq!(launch.check(), Err(LaunchError::BlockTooLarge));
    launch.block = Dim3::line(0);
    assert_eq!(launch.check(), Err(LaunchError::Empty));
    launch.block = Dim3::line(1);
    launch.grid.z = 0;
    assert_eq!(launch.check(), Err(LaunchError::Empty));
}

const MODULE: &str = "
// .visible .entry add(.param .f64 not_this_one)
.version 8.0
.visible .entry add_more(.param .u32 p) { ret; }
/* .entry add( */
.visible .entry add(
    .param .u64 add_param_0,
    .param .s16 add_param_1, // .param .u32 nor_this
    .param .f32 add_param_2
)
{ ret; }
.entry nothing { ret; }
.entry empty() { ret; }
.entry array(.param .align 4 .b8 p[16]) { ret; }
";

#[test]
fn a_kernels_parameters_are_those_of_its_entry() {
    let add = [Param::Bits(64), Param::Bits(16), Param::F32];
    assert_eq!(kernel_parameters(MODULE, "add"), Some(add.to_vec()));
    assert_eq!(kernel_parameters(MODULE, "add_more"), Some(vec![Param::Bits(32)]));
    assert_eq!(kernel_parameters(MODULE, "nothing"), Some(Vec::new()));
    assert_eq!(kernel_parameters(MODULE, "empty"), Some(Vec::new()));
    assert_eq!(kernel_parameters(MODULE, "array"), None);
    assert_eq!(kernel_parameters(MODULE, "ad"), None);
}

#[test]
fn alignment_does_not_change_a_scalar_parameter_type() {
    let ptx = ".entry scale(.param .align 8 .u64 address, .param .u32 count, .param .align 4 .f32 factor) {}";
    assert_eq!(kernel_parameters(ptx, "scale"), Some(vec![Param::Bits(64), Param::Bits(32), Param::F32]));
}

#[test]
fn a_parameter_alignment_must_be_a_power_of_two() {
    for alignment in ["", "0", "3", "eight"] {
        let ptx = format!(".entry scale(.param .align {alignment} .u64 address) {{}}");
        assert_eq!(kernel_parameters(&ptx, "scale"), None);
    }
}

#[test]
fn arguments_have_to_match_the_parameters() {
    let declared = [Param::Bits(64), Param::F32];
    assert_eq!(check(&declared, &[Arg::U64(1), Arg::F32(2.0)]), Ok(()));
    assert_eq!(check(&declared, &[Arg::I64(-1), Arg::F32(2.0)]), Ok(()));
    assert_eq!(check(&declared, &[Arg::U64(1)]), Err(ArgError::Count { declared: 2, given: 1 }));
    assert_eq!(check(&declared, &[Arg::U64(1), Arg::U32(2)]), Err(ArgError::Type { at: 1, declared: Param::F32 }));
    let wide = Err(ArgError::Type { at: 0, declared: Param::Bits(64) });
    assert_eq!(check(&declared, &[Arg::U32(1), Arg::F32(2.0)]), wide);
}

#[test]
fn an_arguments_bytes_start_with_its_value() {
    assert_eq!(Arg::U32(0x0403_0201).bytes(), [1, 2, 3, 4, 0, 0, 0, 0]);
    assert_eq!(Arg::I8(-1).bytes()[0], 0xFF);
    assert_eq!(Arg::Bool(true).bytes()[0], 1);
    assert_eq!(Arg::F32(1.0).bytes()[..4], 1.0f32.to_le_bytes());
    assert_eq!(Arg::F64(-2.5).bytes(), (-2.5f64).to_le_bytes());
}

#[test]
fn devices_get_balanced_parts_in_order() {
    let mut out = [0; 8];
    parts::distribute(&[7, 2, 5], &mut out, |device, start, part| {
        for (i, word) in part.iter_mut().enumerate() {
            *word = device * 10 + start + i;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(out, [70, 71, 72, 23, 24, 25, 56, 57]);
}

#[test]
fn empty_parts_do_not_start_workers() {
    let mut out = [0; 2];
    parts::distribute(&[5, 1, 3], &mut out, |device, _, part| {
        assert_eq!(part.len(), 1);
        part[0] = *device;
        Ok(())
    })
    .unwrap();
    assert_eq!(out, [5, 1]);
    parts::distribute(&[1], &mut out[..0], |_, _, _| panic!()).unwrap();
    assert!(parts::distribute(&[] as &[u32], &mut out, |_, _, _| Ok(())).is_err());
}

#[test]
fn a_missing_part_fails_the_whole_calculation() {
    let mut out = [0; 9];
    let result = parts::distribute(&[0, 1], &mut out, |device, _, _| {
        if *device == 1 { Err(std::io::Error::other("missing")) } else { Ok(()) }
    });
    assert_eq!(result.unwrap_err().to_string(), "missing");
}

fn connected() -> (std::net::TcpStream, std::net::TcpStream) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let client = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    (client, listener.accept().unwrap().0)
}

#[test]
fn remote_parts_return_to_their_own_places() {
    let a = [1.0, -2.0, 3.0, 4.0, 5.0];
    let b = [9.0, 1.5, 7.0, 2.0, 0.5];
    let mut sums = [0.0; 5];
    parts::distribute(&[0, 1], &mut sums, |_, start, out| {
        let (client, server) = connected();
        let worker = std::thread::spawn(move || {
            parts::serve(server, 3, |left, right, result| {
                for i in 0..result.len() {
                    result[i] = left[i] + right[i];
                }
                Ok(())
            })
        });
        let end = start + out.len();
        parts::request(client, start as u32, &a[start..end], &b[start..end], out)?;
        worker.join().unwrap()
    })
    .unwrap();
    assert_eq!(sums, [10.0, -0.5, 10.0, 6.0, 5.5]);
}

#[test]
fn a_wrong_or_truncated_reply_is_refused() {
    use std::io::{ErrorKind, Read, Write};
    for (offset, count, error) in
        [(0u32, 1u32, ErrorKind::InvalidData), (7, 2, ErrorKind::InvalidData), (7, 1, ErrorKind::UnexpectedEof)]
    {
        let (client, mut server) = connected();
        let worker = std::thread::spawn(move || {
            let mut input = [0; 16];
            server.read_exact(&mut input).unwrap();
            server.write_all(&offset.to_le_bytes()).unwrap();
            server.write_all(&count.to_le_bytes()).unwrap();
        });
        let result = parts::request(client, 7, &[1.0], &[2.0], &mut [0.0]);
        worker.join().unwrap();
        assert_eq!(result.unwrap_err().kind(), error);
    }
}

#[test]
fn the_worker_refuses_oversized_or_incomplete_inputs_before_launch() {
    use std::io::{ErrorKind, Write};
    for (limit, error) in [(1, ErrorKind::InvalidData), (2, ErrorKind::UnexpectedEof)] {
        let (mut client, server) = connected();
        client.write_all(&[0, 0, 0, 0, 2, 0, 0, 0]).unwrap();
        drop(client);
        let result = parts::serve(server, limit, |_, _, _| panic!());
        assert_eq!(result.unwrap_err().kind(), error);
    }
}
