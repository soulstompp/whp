<?php
class P { function a(): ?static { return 5; } function b(): static|int { return []; } function c(): static|P { return []; } function d(): self|static { return []; }
  function e(): static|null { return 1; } function f(): P|static|int|null { return []; } }
class R extends P {}
enum E { case X; }
enum F: int { case Y = 1; }
function pe(E $e) { return $e; }
function pf(F|int $e) { return $e; }
function pu(Stringable $s) { return get_class($s); }
class S { function __toString(): string { return "s"; } }
foreach (['a','b','c','d','e','f'] as $m) { try { (new R)->$m(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } }
try { var_dump(pe(E::X)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(pe(F::Y)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(pe("X")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(pf(F::Y)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(pf("1")); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(pu(new S)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
