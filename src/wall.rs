//! The bundled wallpapers: JPEG copies of the artwork supplied in `Ozil_backgrounds`, embedded in the
//! executable so that the installed browser never depends on files next to it. GDI+ has no WebP codec,
//! hence the copies; the originals are left untouched in their folder.
pub struct Wall {
    /// Shown under the tile in the gallery; selection is stored as `tema:<index>`, so the display name can change.
    pub name: &'static str,
    /// Painted on the home page, decoded only when it is actually chosen.
    pub full: &'static [u8],
    /// Small copy for the gallery tiles, so that startup never decodes a 4K image.
    pub thumb: &'static [u8],
}

pub const WALLS: [Wall; 3] = [
    Wall {
        name: "Desert",
        full: include_bytes!("../assets/wall/ozil_3.jpg"),
        thumb: include_bytes!("../assets/wall/ozil_3_t.jpg"),
    },
    Wall {
        name: "DRWT",
        full: include_bytes!("../assets/wall/ozil_4.jpg"),
        thumb: include_bytes!("../assets/wall/ozil_4_t.jpg"),
    },
    Wall {
        name: "BBG",
        full: include_bytes!("../assets/wall/ozil_bbg.jpg"),
        thumb: include_bytes!("../assets/wall/ozil_bbg_t.jpg"),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nama_tampilan_tetap_pada_gambar_asli() {
        let names: Vec<&str> = WALLS.iter().map(|w| w.name).collect();
        assert_eq!(names, ["Desert", "DRWT", "BBG"]);
        assert_eq!(WALLS[1].full, &include_bytes!("../assets/wall/ozil_4.jpg")[..]);
        assert_eq!(WALLS[1].thumb, &include_bytes!("../assets/wall/ozil_4_t.jpg")[..]);
        assert_eq!(WALLS[2].full, &include_bytes!("../assets/wall/ozil_bbg.jpg")[..]);
        assert_eq!(WALLS[2].thumb, &include_bytes!("../assets/wall/ozil_bbg_t.jpg")[..]);
        let lang = include_str!("../assets/lang.txt");
        assert!(lang.lines().any(|l| l == "DRWT|DRWT|DRWT|DRWT|DRWT|DRWT"));
        assert!(lang.lines().any(|l| l == "BBG|BBG|BBG|BBG|BBG|BBG"));
    }
}
