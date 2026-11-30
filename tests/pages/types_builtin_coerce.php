<?php
// t() unwrapped: each case catches its own throw
echo "1: "; try { var_dump(str_repeat("a", "3")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(str_repeat("a", " 3 ")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(str_repeat("a", "3.0")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(str_repeat("a", 3.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "5: "; try { var_dump(str_repeat("a", true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "6: "; try { var_dump(str_repeat("a", "3abc")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "7: "; try { var_dump(str_repeat("a", "x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(str_repeat("a", [])); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "9: "; try { var_dump(str_repeat("a", 1e20)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "10: "; try { var_dump(str_repeat("a", NAN)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "11: "; try { var_dump(strlen(15)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "12: "; try { var_dump(strlen(1.5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "13: "; try { var_dump(strlen(0.1 + 0.2)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "14: "; try { var_dump(strlen(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "15: "; try { var_dump(strlen(false)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "16: "; try { var_dump(strlen(new stdClass)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "18: "; try { var_dump(sqrt("4")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "19: "; try { var_dump(sqrt("4x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "20: "; try { var_dump(sqrt(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "21: "; try { var_dump(abs("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "22: "; try { var_dump(abs("5.5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "23: "; try { var_dump(abs(" -5 ")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "24: "; try { var_dump(abs("1e2")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "25: "; try { var_dump(abs(true)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "26: "; try { var_dump(abs("x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "27: "; try { var_dump(in_array(1, [1], "x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "28: "; try { var_dump(in_array("1", [1], 0.0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "29: "; try { var_dump(implode(",", null)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "30: "; try { var_dump(array_sum(5)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "31: "; try { var_dump(count("x")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "32: "; try { var_dump(chr("65")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "33: "; try { var_dump(substr("abcdef", "1", "2")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "34: "; try { var_dump(str_pad("a", "3", 0)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "35: "; try { var_dump(array_fill(0, "2", 1)); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "36: "; try { var_dump(intdiv("7", "2")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "37: "; try { var_dump(max("a")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
