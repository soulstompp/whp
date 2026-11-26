<?php
// t() unwrapped: each case catches its own throw
function ni(?int $x) { return $x; } function nu(int|null $x) { return $x; } function n(null $x) { return $x; }
function fa(false $x) { return $x; } function tr(true $x) { return $x; } function nf(null|false $x) { return $x; }
function mx(mixed $x) { return $x; }
echo "1: "; try { var_dump(ni(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(ni("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(ni("")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(nu(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(nu("abc")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(n(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(n(0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(n("")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(fa(false)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(fa(0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(fa("")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(fa(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(tr(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(tr(1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(tr(false)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(nf(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(nf(false)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(nf(0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(mx(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(mx("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(mx([1])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(ni()); } catch (ArgumentCountError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
