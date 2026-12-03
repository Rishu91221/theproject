use super::ChunkSession;

pub fn append_chunk(session: &mut ChunkSession, chunk: &[u8]) -> Result<(), String> {
    if session.status != "open" {
        return Err("session not open".into());
    }
    if session.received_size + chunk.len() as u64 > session.total_size {
        return Err("overflow: chunk exceeds total size".into());
    }
    session.received_size += chunk.len() as u64;
    if session.is_complete() {
        session.status = "complete".into();
    }
    Ok(())
}

pub fn expected_seq(session: &ChunkSession, chunk_size: u64) -> u64 {
    if chunk_size == 0 {
        return 0;
    }
    session.received_size / chunk_size
}

pub fn validate_seq(session: &ChunkSession, seq: u64, chunk_size: u64) -> Result<(), String> {
    let expected = expected_seq(session, chunk_size);
    if seq == expected {
        Ok(())
    } else if seq < expected {
        Err("duplicate".into())
    } else {
        Err(format!("out_of_order: expected {}", expected))
    }
}
