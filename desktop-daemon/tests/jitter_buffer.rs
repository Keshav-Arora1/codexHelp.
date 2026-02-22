use desktop_daemon::jitter_buffer::JitterBuffer;

#[test]
fn drops_oldest_at_capacity() {
    let mut jb = JitterBuffer::new(3);
    jb.push(1);
    jb.push(2);
    jb.push(3);
    jb.push(4);

    assert_eq!(jb.pop(), Some(2));
    assert_eq!(jb.pop(), Some(3));
    assert_eq!(jb.pop(), Some(4));
    assert_eq!(jb.pop(), None);
}
