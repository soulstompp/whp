<?php
// t() unwrapped: each case catches its own throw
const CS = "5"; const CI = 7;
function d1(int $x = 5) { return $x; } function d2(float $x = 1) { return $x; } function d3(?int $x = null) { return $x; } function d4(int|null $x = null) { return $x; }
function d5(mixed $x = null) { return $x; } function d6(array $x = []) { return $x; } function d7(iterable $x = [1]) { return $x; } function d8(false $x = false) { return $x; }
function d9(int $x = PHP_INT_MAX) { return $x; } function d11(int $x = CS) { return $x; } function d12(float $x = PHP_INT_MAX) { return $x; }
function d13(string $x = CI) { return $x; } function d14(int|string $x = 1) { return $x; } function d15(float $x = -0) { return $x; } function d16(?string $x = null, int $y = 2) { return [$x, $y]; }
function d17(int $a, ?int $b = null, int $c = 3) { return [$a, $b, $c]; } function d18($x = null) { return $x; } function d19(bool $x = true) { return $x; } function d20(float|int $x = 1) { return $x; }
echo "1: "; try { var_dump(d1()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(d2()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(d3()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(d4()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(d5()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(d6()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(d7()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(d8()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(d9()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(d11()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(d12()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(d13()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(d14()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(d15()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(d16()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(d17(1, c: 9)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(d18()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(d19()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(d20()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(d3(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(d1(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
