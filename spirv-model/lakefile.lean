import Lake
open Lake DSL

package «spirv-model»

@[default_target]
lean_lib SPIRVModel

@[default_target]
lean_exe «spirv-cosim» where
  root := `Main
