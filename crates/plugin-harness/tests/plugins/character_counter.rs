use phoenix_runtime::Decoration;
use plugin_harness::scenario;

scenario!(draws_the_count_as_used_over_limit, |app| {
   let drawn = app.decorations(Decoration::ComposerCount, 2000 << 32 | 124);

   assert_eq!(
      drawn.iter().map(|drawn| drawn.text()).collect::<Vec<_>>(),
      ["124/2000"]
   );
});
