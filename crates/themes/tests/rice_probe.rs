//! Temporary, on the fork's ci branch only: what a theme file paints on phones.

use phoenix_themes::{
   ThemeSpec,
   mobile::{
      Base,
      Confidence,
      LISTS,
      Rgba,
      SlotMap,
      from_rgba,
   },
};

#[test]
fn rice_probe() {
   let Ok(path) = std::env::var("RICE_THEME") else {
      return;
   };
   let text = std::fs::read_to_string(&path).expect("theme file");
   let slots = LISTS.last().expect("a list");
   let stock: [Vec<Rgba>; 4] = Base::ALL.map(|base| {
      slots
         .iter()
         .map(|slot| slot.stock[base.index()].to_be_bytes().map(|byte| f32::from(byte) / 255.0))
         .collect()
   });
   let anchors: Vec<(&str, usize)> = slots
      .iter()
      .enumerate()
      .filter(|(_, slot)| slot.confidence == Confidence::Anchor)
      .map(|(at, slot)| (slot.name, at * 16))
      .collect();
   let map = SlotMap::validate(slots.len(), &anchors, [stock[0].as_slice(), stock[1].as_slice(), stock[2].as_slice(), stock[3].as_slice()])
      .expect("fits");
   let painted = map.paint(&[ThemeSpec::parse_file(&path, &text).expect("parses")]);
   let paintable = slots.iter().filter(|slot| slot.confidence.paints()).count();
   for base in [Base::Darker, Base::Midnight, Base::Light] {
      let coverage = &painted.coverage[base.index()];
      println!(
         "RICE {base:?}: wrote {} of {} slots ({} paintable), {} names reach none",
         coverage.written,
         slots.len(),
         paintable,
         coverage.unmatched.len()
      );
   }
   println!("RICE unmatched: {}", painted.coverage[Base::Darker.index()].unmatched.join(" "));
   let at = Base::Darker.index();
   for (index, slot) in slots.iter().enumerate() {
      let now = from_rgba(painted.tables[at][index]);
      let was = from_rgba(stock[at][index]);
      let mark = if now == was { "=" } else { ">" };
      println!("RICE slot {} {} {} {}", slot.name, was.to_hex(), mark, now.to_hex());
      if was.a == u8::MAX && now.a != u8::MAX {
         println!("RICE thin {} {} {}", slot.name, was.to_hex(), now.to_hex());
      }
   }
}
