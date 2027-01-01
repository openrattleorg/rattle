"""free_ports.py refuses a port read from a dropped listener."""
import contextlib
import io
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock
from io import StringIO
from unittest.mock import patch

import free_ports


class FreePorts(unittest.TestCase):
    def test_a_port_from_a_dropped_listener_is_refused(self):
        text = 'let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();\n'
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_a_tuple_address_is_refused_too(self):
        text = 'let p = TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port();\n'
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_a_question_mark_or_expect_chain_is_refused(self):
        for text in ('let p = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();\n',
                     'let p = TcpListener::bind("[::1]:0").expect("bind").local_addr().unwrap().port();\n'):
            self.assertEqual(len(free_ports.problems("a.rs", text)), 1, text)

    def test_wrapped_chain_reports_the_bind_line_only(self):
        call = 'TcpListener::bind("127.0.0.1:0")\n    .unwrap()\n    .local_addr().unwrap().port();'
        found = free_ports.problems("a.rs", "\nlet p = " + call)
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].startswith("a.rs:2:"))
        for example in ["/* " + call + " */", "// " + call.replace("\n", ""), 'r#"' + call + '"#']:
            self.assertEqual(free_ports.problems("a.rs", example), [])

    def test_a_kept_listener_passes(self):
        text = ('let listener = TcpListener::bind("127.0.0.1:0").unwrap();\n'
                'let port = listener.local_addr().unwrap().port();\n')
        self.assertEqual(free_ports.problems("a.rs", text), [])

    def test_no_comment_excuses_a_probe_for_a_closed_port(self):
        text = ('// free-port-probe: nothing listens\n'
                'let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();\n')
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_bind_then_drop_on_later_lines_is_refused(self):
        text = ('fn a() {\n'
                '    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();\n'
                '    let address = listener.local_addr().unwrap();\n'
                '    drop(listener);\n'
                '    assert!(TcpStream::connect(address).is_err());\n'
                '}\n')
        self.assertEqual([line.split(":")[1] for line in free_ports.problems("a.rs", text)], ["2"])

    def test_a_block_whose_value_is_the_port_is_refused(self):
        text = ('fn free_port() -> u16 {\n'
                '    let listener = TcpListener::bind("127.0.0.1:0").unwrap();\n'
                '    listener.local_addr().unwrap().port()\n'
                '}\n')
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_a_listener_from_a_helper_that_is_dropped_is_refused(self):
        text = ('fn a() {\n'
                '    let (listener, address) = bind();\n'
                '    drop(listener);\n'
                '    assert!(TcpStream::connect(address).is_err());\n'
                '}\n')
        self.assertEqual([line.split(":")[1] for line in free_ports.problems("a.rs", text)], ["2"])

    def test_a_listener_from_a_helper_that_is_used_first_passes(self):
        text = ('fn a() {\n'
                '    let (listener, address) = bind();\n'
                '    connect(address);\n'
                '    drop(listener);\n'
                '    let (listener, address) = bind();\n'
                '    connect(address);\n'
                '}\n')
        self.assertEqual(free_ports.problems("a.rs", text), [])

    def test_a_listener_dropped_when_its_port_is_done_with_passes(self):
        text = ('fn a() {\n'
                '    let listener = TcpListener::bind("127.0.0.1:0").unwrap();\n'
                '    let port = listener.local_addr().unwrap().port();\n'
                '    connect(port);\n'
                '    drop(listener);\n'
                '}\n'
                'fn b(port: u16) {}\n')
        self.assertEqual(free_ports.problems("a.rs", text), [])

    def test_rust_characters_before_a_bind_do_not_hide_it(self):
        call = 'TcpListener::bind("127.0.0.1:0").unwrap().local_addr();'
        for literal in ("'\"'", "b'\"'", r"""'\"'""", r"'\''", r"'\u{22}'", r"b'\x22'"):
            with self.subTest(literal=literal):
                text = f"let c = {literal};\n{call}"
                found = free_ports.problems("a.rs", text)
                self.assertEqual(len(found), 1)
                self.assertTrue(found[0].startswith("a.rs:2:"))

    def test_a_comment_in_a_comment_does_not_hide_a_bind(self):
        text = '/* a /* b */ " */ TcpListener::bind("127.0.0.1:0").unwrap().local_addr(); // "'
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_a_long_list_of_kept_listeners_is_read_quickly(self):
        text = "[" + 'TcpListener::bind("127.0.0.1:0").unwrap(),\n' * 2000 + "]"
        start = time.monotonic()
        self.assertEqual(free_ports.problems("a.rs", text), [])
        self.assertLess(time.monotonic() - start, 20)

    def test_lifetimes_do_not_swallow_a_bind(self):
        text = """fn f<'a>(x: &'a str) {
            TcpListener::bind("127.0.0.1:0").unwrap().local_addr();
        }"""
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_raw_strings_can_end_in_a_backslash(self):
        for raw in (r'r"C:\"', r'r##"C:\"##', r'br"C:\"', r'cr"C:\"'):
            with self.subTest(raw=raw):
                text = f'let path = {raw}; TcpListener::bind("127.0.0.1:0").unwrap().local_addr();'
                self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    def test_raw_string_prefix_must_not_be_part_of_an_identifier(self):
        text = ('identifierr#"ordinary"; TcpListener::bind("127.0.0.1:0").unwrap().local_addr(); '
                '"marker"#')
        self.assertEqual(len(free_ports.problems("a.rs", text)), 1)

    @unittest.skipUnless((free_ports.ROOT / ".git").exists(), "ci_controls.py runs a copy that git does not know")
    def test_the_tree_has_none(self):
        self.assertEqual(free_ports.main([]), 0)

    def test_a_new_file_ends_in_rt_and_is_read_too(self):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "stack/a/src").mkdir(parents=True)
            (Path(folder) / "stack/a/src/tests.rt").write_text('let p = TcpListener::bind("127.0.0.1:0").unwrap().local_addr();\n')
            for command in (["init", "-q"], ["add", "."]):
                subprocess.run(["git", *command], cwd=folder, check=True)
            with mock.patch.object(free_ports, "ROOT", Path(folder)), contextlib.redirect_stdout(io.StringIO()) as shown:
                self.assertEqual(free_ports.main([]), 1)
        self.assertIn("tests.rt:1:", shown.getvalue())

    def test_a_file_is_closed_after_it_is_scanned(self):
        with StringIO("") as source:
            with patch.object(free_ports, "open", return_value=source, create=True):
                self.assertEqual(free_ports.main(["a.rs"]), 0)
            self.assertTrue(source.closed)


if __name__ == "__main__":
    unittest.main()
