//! Pembukaan database SQLite terenkripsi (SQLCipher).

use rusqlite::{Connection, Result};

/// Membuka database pada `path` dengan kunci `key`. Tanpa kunci yang benar,
/// berkas tidak dapat dibaca.
pub fn open_encrypted(path: &str, key: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "key", key)?;
    // Memaksa pembacaan pertama agar kunci yang salah langsung ketahuan.
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })?;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(name: &str) -> String {
        let mut p = std::env::temp_dir();
        p.push(format!("praktikin-test-{}-{}.db", name, std::process::id()));
        let _ = std::fs::remove_file(&p);
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn data_terbaca_dengan_kunci_benar() {
        let path = temp_db("benar");
        {
            let c = open_encrypted(&path, "kunci-uji").unwrap();
            c.execute("CREATE TABLE t (x TEXT)", []).unwrap();
            c.execute("INSERT INTO t VALUES ('rahasia')", []).unwrap();
        }
        let c = open_encrypted(&path, "kunci-uji").unwrap();
        let x: String = c.query_row("SELECT x FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(x, "rahasia");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn berkas_tidak_terbaca_tanpa_kunci_benar() {
        let path = temp_db("salah");
        {
            let c = open_encrypted(&path, "kunci-uji").unwrap();
            c.execute("CREATE TABLE t (x TEXT)", []).unwrap();
        }
        assert!(open_encrypted(&path, "kunci-salah").is_err());
        let _ = std::fs::remove_file(&path);
    }
}
