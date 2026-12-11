import Aeneas

/-!
Smoke file for the pinned toolchain: the `import Aeneas` above only resolves if
the Aeneas Lean library at `/opt/aeneas/backends/lean` built against the pinned
Lean toolchain. The `#check` and `example` confirm the file elaborates.
-/

#check True

example : True := trivial
