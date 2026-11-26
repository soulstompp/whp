<?php
// t() unwrapped: each case catches its own throw
function s(string $x) { return $x; }
echo "1: "; try { var_dump(s(5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(s(-5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(s(PHP_INT_MIN)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(s(1.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(s(1.5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(s(-0.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(s(0.1 + 0.2)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(s(1/3)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(s(1e14)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(s(123456789012345.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(s(1e15)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(s(1e20)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(s(-1e-10)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(s(0.0001)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(s(0.00001)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(s(PHP_INT_MAX + 1.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "17: "; try { var_dump(s(INF)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(s(-INF)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(s(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(s(false)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(s("abc")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(s(null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "23: "; try { var_dump(s([])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "24: "; try { var_dump(s(new stdClass)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
// 25: resources, which whp does not have
