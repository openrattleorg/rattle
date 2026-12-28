import Lake
open Lake DSL

package «ptx-model»

@[default_target]
lean_lib PTXModel where
  globs := #[.one `PTXModel]

@[default_target]
lean_exe «ptx-cosim» where
  root := `PTXModel.Main
