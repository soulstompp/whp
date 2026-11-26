<?php
// Each of PHP's built-ins whp has, given too few or too many arguments, or one a parameter does not
// take: what PHP throws, and whether its trace shows the call.
class S { function __toString(): string { return "s"; } }
try { $r = abs(""); echo "1: no error\n"; } catch (Throwable $t) { echo "1: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs("abc"); echo "2: no error\n"; } catch (Throwable $t) { echo "2: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs("5abc"); echo "3: no error\n"; } catch (Throwable $t) { echo "3: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs([]); echo "4: no error\n"; } catch (Throwable $t) { echo "4: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs([1]); echo "5: no error\n"; } catch (Throwable $t) { echo "5: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs(new stdClass); echo "6: no error\n"; } catch (Throwable $t) { echo "6: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs(new S); echo "7: no error\n"; } catch (Throwable $t) { echo "7: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs(); echo "8: no error\n"; } catch (Throwable $t) { echo "8: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs(1, 1); echo "9: no error\n"; } catch (Throwable $t) { echo "9: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(INF, 2, 0); echo "10: no error\n"; } catch (Throwable $t) { echo "10: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(NAN, 2, 0); echo "11: no error\n"; } catch (Throwable $t) { echo "11: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(1e20, 2, 0); echo "12: no error\n"; } catch (Throwable $t) { echo "12: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill("", 2, 0); echo "13: no error\n"; } catch (Throwable $t) { echo "13: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill("abc", 2, 0); echo "14: no error\n"; } catch (Throwable $t) { echo "14: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill("5abc", 2, 0); echo "15: no error\n"; } catch (Throwable $t) { echo "15: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill([], 2, 0); echo "16: no error\n"; } catch (Throwable $t) { echo "16: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill([1], 2, 0); echo "17: no error\n"; } catch (Throwable $t) { echo "17: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(new stdClass, 2, 0); echo "18: no error\n"; } catch (Throwable $t) { echo "18: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(new S, 2, 0); echo "19: no error\n"; } catch (Throwable $t) { echo "19: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, -1, 0); echo "20: no error\n"; } catch (Throwable $t) { echo "20: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, INF, 0); echo "21: no error\n"; } catch (Throwable $t) { echo "21: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, NAN, 0); echo "22: no error\n"; } catch (Throwable $t) { echo "22: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, 1e20, 0); echo "23: no error\n"; } catch (Throwable $t) { echo "23: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, "", 0); echo "24: no error\n"; } catch (Throwable $t) { echo "24: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, "abc", 0); echo "25: no error\n"; } catch (Throwable $t) { echo "25: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, "5abc", 0); echo "26: no error\n"; } catch (Throwable $t) { echo "26: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, [], 0); echo "27: no error\n"; } catch (Throwable $t) { echo "27: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, [1], 0); echo "28: no error\n"; } catch (Throwable $t) { echo "28: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, new stdClass, 0); echo "29: no error\n"; } catch (Throwable $t) { echo "29: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, new S, 0); echo "30: no error\n"; } catch (Throwable $t) { echo "30: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, 2); echo "31: no error\n"; } catch (Throwable $t) { echo "31: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, 2, 0, 1); echo "32: no error\n"; } catch (Throwable $t) { echo "32: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists([], [1]); echo "33: no error\n"; } catch (Throwable $t) { echo "33: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists([1], [1]); echo "34: no error\n"; } catch (Throwable $t) { echo "34: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(new stdClass, [1]); echo "35: no error\n"; } catch (Throwable $t) { echo "35: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(new S, [1]); echo "36: no error\n"; } catch (Throwable $t) { echo "36: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, null); echo "37: no error\n"; } catch (Throwable $t) { echo "37: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, false); echo "38: no error\n"; } catch (Throwable $t) { echo "38: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, true); echo "39: no error\n"; } catch (Throwable $t) { echo "39: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, 0); echo "40: no error\n"; } catch (Throwable $t) { echo "40: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, -1); echo "41: no error\n"; } catch (Throwable $t) { echo "41: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, 1.5); echo "42: no error\n"; } catch (Throwable $t) { echo "42: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, INF); echo "43: no error\n"; } catch (Throwable $t) { echo "43: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, NAN); echo "44: no error\n"; } catch (Throwable $t) { echo "44: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, 1e20); echo "45: no error\n"; } catch (Throwable $t) { echo "45: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, ""); echo "46: no error\n"; } catch (Throwable $t) { echo "46: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "abc"); echo "47: no error\n"; } catch (Throwable $t) { echo "47: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "5"); echo "48: no error\n"; } catch (Throwable $t) { echo "48: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "5abc"); echo "49: no error\n"; } catch (Throwable $t) { echo "49: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, " 5"); echo "50: no error\n"; } catch (Throwable $t) { echo "50: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "5 "); echo "51: no error\n"; } catch (Throwable $t) { echo "51: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "1.5"); echo "52: no error\n"; } catch (Throwable $t) { echo "52: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, new stdClass); echo "53: no error\n"; } catch (Throwable $t) { echo "53: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, new S); echo "54: no error\n"; } catch (Throwable $t) { echo "54: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0); echo "55: no error\n"; } catch (Throwable $t) { echo "55: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, [1], 1); echo "56: no error\n"; } catch (Throwable $t) { echo "56: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(null, 1, false); echo "57: no error\n"; } catch (Throwable $t) { echo "57: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(false, 1, false); echo "58: no error\n"; } catch (Throwable $t) { echo "58: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(true, 1, false); echo "59: no error\n"; } catch (Throwable $t) { echo "59: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(0, 1, false); echo "60: no error\n"; } catch (Throwable $t) { echo "60: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(-1, 1, false); echo "61: no error\n"; } catch (Throwable $t) { echo "61: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(1.5, 1, false); echo "62: no error\n"; } catch (Throwable $t) { echo "62: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(INF, 1, false); echo "63: no error\n"; } catch (Throwable $t) { echo "63: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(NAN, 1, false); echo "64: no error\n"; } catch (Throwable $t) { echo "64: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(1e20, 1, false); echo "65: no error\n"; } catch (Throwable $t) { echo "65: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("", 1, false); echo "66: no error\n"; } catch (Throwable $t) { echo "66: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("abc", 1, false); echo "67: no error\n"; } catch (Throwable $t) { echo "67: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("5", 1, false); echo "68: no error\n"; } catch (Throwable $t) { echo "68: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("5abc", 1, false); echo "69: no error\n"; } catch (Throwable $t) { echo "69: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(" 5", 1, false); echo "70: no error\n"; } catch (Throwable $t) { echo "70: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("5 ", 1, false); echo "71: no error\n"; } catch (Throwable $t) { echo "71: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("1.5", 1, false); echo "72: no error\n"; } catch (Throwable $t) { echo "72: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(new stdClass, 1, false); echo "73: no error\n"; } catch (Throwable $t) { echo "73: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(new S, 1, false); echo "74: no error\n"; } catch (Throwable $t) { echo "74: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys([1], 1, []); echo "75: no error\n"; } catch (Throwable $t) { echo "75: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys([1], 1, [1]); echo "76: no error\n"; } catch (Throwable $t) { echo "76: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys([1], 1, new stdClass); echo "77: no error\n"; } catch (Throwable $t) { echo "77: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys([1], 1, new S); echo "78: no error\n"; } catch (Throwable $t) { echo "78: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys([1], 1, false, 1); echo "79: no error\n"; } catch (Throwable $t) { echo "79: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_pop($v0); echo "80: no error\n"; } catch (Throwable $t) { echo "80: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = array_pop($v0); echo "81: no error\n"; } catch (Throwable $t) { echo "81: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = array_pop($v0); echo "82: no error\n"; } catch (Throwable $t) { echo "82: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = array_pop($v0); echo "83: no error\n"; } catch (Throwable $t) { echo "83: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_pop($v0); echo "84: no error\n"; } catch (Throwable $t) { echo "84: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = array_pop($v0); echo "85: no error\n"; } catch (Throwable $t) { echo "85: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = array_pop($v0); echo "86: no error\n"; } catch (Throwable $t) { echo "86: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = array_pop($v0); echo "87: no error\n"; } catch (Throwable $t) { echo "87: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_pop($v0); echo "88: no error\n"; } catch (Throwable $t) { echo "88: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = array_pop($v0); echo "89: no error\n"; } catch (Throwable $t) { echo "89: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_pop($v0); echo "90: no error\n"; } catch (Throwable $t) { echo "90: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = array_pop($v0); echo "91: no error\n"; } catch (Throwable $t) { echo "91: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = array_pop($v0); echo "92: no error\n"; } catch (Throwable $t) { echo "92: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = array_pop($v0); echo "93: no error\n"; } catch (Throwable $t) { echo "93: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = array_pop($v0); echo "94: no error\n"; } catch (Throwable $t) { echo "94: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = array_pop($v0); echo "95: no error\n"; } catch (Throwable $t) { echo "95: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_pop($v0); echo "96: no error\n"; } catch (Throwable $t) { echo "96: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = array_pop($v0); echo "97: no error\n"; } catch (Throwable $t) { echo "97: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_pop(); echo "98: no error\n"; } catch (Throwable $t) { echo "98: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = array_pop($v0, 1); echo "99: no error\n"; } catch (Throwable $t) { echo "99: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_push($v0, 2); echo "100: no error\n"; } catch (Throwable $t) { echo "100: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = array_push($v0, 2); echo "101: no error\n"; } catch (Throwable $t) { echo "101: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = array_push($v0, 2); echo "102: no error\n"; } catch (Throwable $t) { echo "102: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = array_push($v0, 2); echo "103: no error\n"; } catch (Throwable $t) { echo "103: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_push($v0, 2); echo "104: no error\n"; } catch (Throwable $t) { echo "104: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = array_push($v0, 2); echo "105: no error\n"; } catch (Throwable $t) { echo "105: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = array_push($v0, 2); echo "106: no error\n"; } catch (Throwable $t) { echo "106: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = array_push($v0, 2); echo "107: no error\n"; } catch (Throwable $t) { echo "107: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_push($v0, 2); echo "108: no error\n"; } catch (Throwable $t) { echo "108: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = array_push($v0, 2); echo "109: no error\n"; } catch (Throwable $t) { echo "109: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_push($v0, 2); echo "110: no error\n"; } catch (Throwable $t) { echo "110: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = array_push($v0, 2); echo "111: no error\n"; } catch (Throwable $t) { echo "111: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = array_push($v0, 2); echo "112: no error\n"; } catch (Throwable $t) { echo "112: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = array_push($v0, 2); echo "113: no error\n"; } catch (Throwable $t) { echo "113: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = array_push($v0, 2); echo "114: no error\n"; } catch (Throwable $t) { echo "114: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = array_push($v0, 2); echo "115: no error\n"; } catch (Throwable $t) { echo "115: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_push($v0, 2); echo "116: no error\n"; } catch (Throwable $t) { echo "116: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = array_push($v0, 2); echo "117: no error\n"; } catch (Throwable $t) { echo "117: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(null, false); echo "118: no error\n"; } catch (Throwable $t) { echo "118: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(false, false); echo "119: no error\n"; } catch (Throwable $t) { echo "119: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(true, false); echo "120: no error\n"; } catch (Throwable $t) { echo "120: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(0, false); echo "121: no error\n"; } catch (Throwable $t) { echo "121: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(-1, false); echo "122: no error\n"; } catch (Throwable $t) { echo "122: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(1.5, false); echo "123: no error\n"; } catch (Throwable $t) { echo "123: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(INF, false); echo "124: no error\n"; } catch (Throwable $t) { echo "124: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(NAN, false); echo "125: no error\n"; } catch (Throwable $t) { echo "125: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(1e20, false); echo "126: no error\n"; } catch (Throwable $t) { echo "126: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("", false); echo "127: no error\n"; } catch (Throwable $t) { echo "127: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("abc", false); echo "128: no error\n"; } catch (Throwable $t) { echo "128: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("5", false); echo "129: no error\n"; } catch (Throwable $t) { echo "129: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("5abc", false); echo "130: no error\n"; } catch (Throwable $t) { echo "130: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(" 5", false); echo "131: no error\n"; } catch (Throwable $t) { echo "131: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("5 ", false); echo "132: no error\n"; } catch (Throwable $t) { echo "132: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("1.5", false); echo "133: no error\n"; } catch (Throwable $t) { echo "133: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(new stdClass, false); echo "134: no error\n"; } catch (Throwable $t) { echo "134: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(new S, false); echo "135: no error\n"; } catch (Throwable $t) { echo "135: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse([1], []); echo "136: no error\n"; } catch (Throwable $t) { echo "136: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse([1], [1]); echo "137: no error\n"; } catch (Throwable $t) { echo "137: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse([1], new stdClass); echo "138: no error\n"; } catch (Throwable $t) { echo "138: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse([1], new S); echo "139: no error\n"; } catch (Throwable $t) { echo "139: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse([1], false, 1); echo "140: no error\n"; } catch (Throwable $t) { echo "140: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, null, false); echo "141: no error\n"; } catch (Throwable $t) { echo "141: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, false, false); echo "142: no error\n"; } catch (Throwable $t) { echo "142: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, true, false); echo "143: no error\n"; } catch (Throwable $t) { echo "143: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, 0, false); echo "144: no error\n"; } catch (Throwable $t) { echo "144: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, -1, false); echo "145: no error\n"; } catch (Throwable $t) { echo "145: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, 1.5, false); echo "146: no error\n"; } catch (Throwable $t) { echo "146: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, INF, false); echo "147: no error\n"; } catch (Throwable $t) { echo "147: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, NAN, false); echo "148: no error\n"; } catch (Throwable $t) { echo "148: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, 1e20, false); echo "149: no error\n"; } catch (Throwable $t) { echo "149: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "", false); echo "150: no error\n"; } catch (Throwable $t) { echo "150: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "abc", false); echo "151: no error\n"; } catch (Throwable $t) { echo "151: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "5", false); echo "152: no error\n"; } catch (Throwable $t) { echo "152: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "5abc", false); echo "153: no error\n"; } catch (Throwable $t) { echo "153: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, " 5", false); echo "154: no error\n"; } catch (Throwable $t) { echo "154: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "5 ", false); echo "155: no error\n"; } catch (Throwable $t) { echo "155: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "1.5", false); echo "156: no error\n"; } catch (Throwable $t) { echo "156: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, new stdClass, false); echo "157: no error\n"; } catch (Throwable $t) { echo "157: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, new S, false); echo "158: no error\n"; } catch (Throwable $t) { echo "158: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, [1], []); echo "159: no error\n"; } catch (Throwable $t) { echo "159: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, [1], [1]); echo "160: no error\n"; } catch (Throwable $t) { echo "160: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, [1], new stdClass); echo "161: no error\n"; } catch (Throwable $t) { echo "161: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, [1], new S); echo "162: no error\n"; } catch (Throwable $t) { echo "162: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, [1], false, 1); echo "163: no error\n"; } catch (Throwable $t) { echo "163: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_shift($v0); echo "164: no error\n"; } catch (Throwable $t) { echo "164: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = array_shift($v0); echo "165: no error\n"; } catch (Throwable $t) { echo "165: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = array_shift($v0); echo "166: no error\n"; } catch (Throwable $t) { echo "166: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = array_shift($v0); echo "167: no error\n"; } catch (Throwable $t) { echo "167: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_shift($v0); echo "168: no error\n"; } catch (Throwable $t) { echo "168: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = array_shift($v0); echo "169: no error\n"; } catch (Throwable $t) { echo "169: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = array_shift($v0); echo "170: no error\n"; } catch (Throwable $t) { echo "170: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = array_shift($v0); echo "171: no error\n"; } catch (Throwable $t) { echo "171: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_shift($v0); echo "172: no error\n"; } catch (Throwable $t) { echo "172: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = array_shift($v0); echo "173: no error\n"; } catch (Throwable $t) { echo "173: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_shift($v0); echo "174: no error\n"; } catch (Throwable $t) { echo "174: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = array_shift($v0); echo "175: no error\n"; } catch (Throwable $t) { echo "175: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = array_shift($v0); echo "176: no error\n"; } catch (Throwable $t) { echo "176: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = array_shift($v0); echo "177: no error\n"; } catch (Throwable $t) { echo "177: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = array_shift($v0); echo "178: no error\n"; } catch (Throwable $t) { echo "178: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = array_shift($v0); echo "179: no error\n"; } catch (Throwable $t) { echo "179: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_shift($v0); echo "180: no error\n"; } catch (Throwable $t) { echo "180: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = array_shift($v0); echo "181: no error\n"; } catch (Throwable $t) { echo "181: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_shift(); echo "182: no error\n"; } catch (Throwable $t) { echo "182: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = array_shift($v0, 1); echo "183: no error\n"; } catch (Throwable $t) { echo "183: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(null, 0, 1, false); echo "184: no error\n"; } catch (Throwable $t) { echo "184: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(false, 0, 1, false); echo "185: no error\n"; } catch (Throwable $t) { echo "185: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(true, 0, 1, false); echo "186: no error\n"; } catch (Throwable $t) { echo "186: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(0, 0, 1, false); echo "187: no error\n"; } catch (Throwable $t) { echo "187: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(-1, 0, 1, false); echo "188: no error\n"; } catch (Throwable $t) { echo "188: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(1.5, 0, 1, false); echo "189: no error\n"; } catch (Throwable $t) { echo "189: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(INF, 0, 1, false); echo "190: no error\n"; } catch (Throwable $t) { echo "190: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(NAN, 0, 1, false); echo "191: no error\n"; } catch (Throwable $t) { echo "191: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(1e20, 0, 1, false); echo "192: no error\n"; } catch (Throwable $t) { echo "192: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("", 0, 1, false); echo "193: no error\n"; } catch (Throwable $t) { echo "193: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("abc", 0, 1, false); echo "194: no error\n"; } catch (Throwable $t) { echo "194: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("5", 0, 1, false); echo "195: no error\n"; } catch (Throwable $t) { echo "195: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("5abc", 0, 1, false); echo "196: no error\n"; } catch (Throwable $t) { echo "196: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(" 5", 0, 1, false); echo "197: no error\n"; } catch (Throwable $t) { echo "197: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("5 ", 0, 1, false); echo "198: no error\n"; } catch (Throwable $t) { echo "198: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("1.5", 0, 1, false); echo "199: no error\n"; } catch (Throwable $t) { echo "199: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(new stdClass, 0, 1, false); echo "200: no error\n"; } catch (Throwable $t) { echo "200: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(new S, 0, 1, false); echo "201: no error\n"; } catch (Throwable $t) { echo "201: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], INF, 1, false); echo "202: no error\n"; } catch (Throwable $t) { echo "202: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], NAN, 1, false); echo "203: no error\n"; } catch (Throwable $t) { echo "203: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 1e20, 1, false); echo "204: no error\n"; } catch (Throwable $t) { echo "204: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "", 1, false); echo "205: no error\n"; } catch (Throwable $t) { echo "205: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "abc", 1, false); echo "206: no error\n"; } catch (Throwable $t) { echo "206: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "5abc", 1, false); echo "207: no error\n"; } catch (Throwable $t) { echo "207: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], [], 1, false); echo "208: no error\n"; } catch (Throwable $t) { echo "208: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], [1], 1, false); echo "209: no error\n"; } catch (Throwable $t) { echo "209: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], new stdClass, 1, false); echo "210: no error\n"; } catch (Throwable $t) { echo "210: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], new S, 1, false); echo "211: no error\n"; } catch (Throwable $t) { echo "211: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, INF, false); echo "212: no error\n"; } catch (Throwable $t) { echo "212: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, NAN, false); echo "213: no error\n"; } catch (Throwable $t) { echo "213: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1e20, false); echo "214: no error\n"; } catch (Throwable $t) { echo "214: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "", false); echo "215: no error\n"; } catch (Throwable $t) { echo "215: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "abc", false); echo "216: no error\n"; } catch (Throwable $t) { echo "216: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "5abc", false); echo "217: no error\n"; } catch (Throwable $t) { echo "217: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, [], false); echo "218: no error\n"; } catch (Throwable $t) { echo "218: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, [1], false); echo "219: no error\n"; } catch (Throwable $t) { echo "219: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, new stdClass, false); echo "220: no error\n"; } catch (Throwable $t) { echo "220: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, new S, false); echo "221: no error\n"; } catch (Throwable $t) { echo "221: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1, []); echo "222: no error\n"; } catch (Throwable $t) { echo "222: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1, [1]); echo "223: no error\n"; } catch (Throwable $t) { echo "223: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1, new stdClass); echo "224: no error\n"; } catch (Throwable $t) { echo "224: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1, new S); echo "225: no error\n"; } catch (Throwable $t) { echo "225: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1, false, 1); echo "226: no error\n"; } catch (Throwable $t) { echo "226: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(null); echo "227: no error\n"; } catch (Throwable $t) { echo "227: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(false); echo "228: no error\n"; } catch (Throwable $t) { echo "228: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(true); echo "229: no error\n"; } catch (Throwable $t) { echo "229: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(0); echo "230: no error\n"; } catch (Throwable $t) { echo "230: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(-1); echo "231: no error\n"; } catch (Throwable $t) { echo "231: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(1.5); echo "232: no error\n"; } catch (Throwable $t) { echo "232: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(INF); echo "233: no error\n"; } catch (Throwable $t) { echo "233: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(NAN); echo "234: no error\n"; } catch (Throwable $t) { echo "234: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(1e20); echo "235: no error\n"; } catch (Throwable $t) { echo "235: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(""); echo "236: no error\n"; } catch (Throwable $t) { echo "236: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("abc"); echo "237: no error\n"; } catch (Throwable $t) { echo "237: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("5"); echo "238: no error\n"; } catch (Throwable $t) { echo "238: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("5abc"); echo "239: no error\n"; } catch (Throwable $t) { echo "239: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(" 5"); echo "240: no error\n"; } catch (Throwable $t) { echo "240: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("5 "); echo "241: no error\n"; } catch (Throwable $t) { echo "241: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("1.5"); echo "242: no error\n"; } catch (Throwable $t) { echo "242: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(new stdClass); echo "243: no error\n"; } catch (Throwable $t) { echo "243: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(new S); echo "244: no error\n"; } catch (Throwable $t) { echo "244: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum(); echo "245: no error\n"; } catch (Throwable $t) { echo "245: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum([1], 1); echo "246: no error\n"; } catch (Throwable $t) { echo "246: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_unshift($v0, 2); echo "247: no error\n"; } catch (Throwable $t) { echo "247: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = array_unshift($v0, 2); echo "248: no error\n"; } catch (Throwable $t) { echo "248: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = array_unshift($v0, 2); echo "249: no error\n"; } catch (Throwable $t) { echo "249: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = array_unshift($v0, 2); echo "250: no error\n"; } catch (Throwable $t) { echo "250: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_unshift($v0, 2); echo "251: no error\n"; } catch (Throwable $t) { echo "251: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = array_unshift($v0, 2); echo "252: no error\n"; } catch (Throwable $t) { echo "252: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = array_unshift($v0, 2); echo "253: no error\n"; } catch (Throwable $t) { echo "253: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = array_unshift($v0, 2); echo "254: no error\n"; } catch (Throwable $t) { echo "254: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_unshift($v0, 2); echo "255: no error\n"; } catch (Throwable $t) { echo "255: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = array_unshift($v0, 2); echo "256: no error\n"; } catch (Throwable $t) { echo "256: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_unshift($v0, 2); echo "257: no error\n"; } catch (Throwable $t) { echo "257: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = array_unshift($v0, 2); echo "258: no error\n"; } catch (Throwable $t) { echo "258: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = array_unshift($v0, 2); echo "259: no error\n"; } catch (Throwable $t) { echo "259: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = array_unshift($v0, 2); echo "260: no error\n"; } catch (Throwable $t) { echo "260: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = array_unshift($v0, 2); echo "261: no error\n"; } catch (Throwable $t) { echo "261: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = array_unshift($v0, 2); echo "262: no error\n"; } catch (Throwable $t) { echo "262: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_unshift($v0, 2); echo "263: no error\n"; } catch (Throwable $t) { echo "263: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = array_unshift($v0, 2); echo "264: no error\n"; } catch (Throwable $t) { echo "264: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(null); echo "265: no error\n"; } catch (Throwable $t) { echo "265: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(false); echo "266: no error\n"; } catch (Throwable $t) { echo "266: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(true); echo "267: no error\n"; } catch (Throwable $t) { echo "267: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(0); echo "268: no error\n"; } catch (Throwable $t) { echo "268: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(-1); echo "269: no error\n"; } catch (Throwable $t) { echo "269: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(1.5); echo "270: no error\n"; } catch (Throwable $t) { echo "270: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(INF); echo "271: no error\n"; } catch (Throwable $t) { echo "271: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(NAN); echo "272: no error\n"; } catch (Throwable $t) { echo "272: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(1e20); echo "273: no error\n"; } catch (Throwable $t) { echo "273: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(""); echo "274: no error\n"; } catch (Throwable $t) { echo "274: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("abc"); echo "275: no error\n"; } catch (Throwable $t) { echo "275: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("5"); echo "276: no error\n"; } catch (Throwable $t) { echo "276: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("5abc"); echo "277: no error\n"; } catch (Throwable $t) { echo "277: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(" 5"); echo "278: no error\n"; } catch (Throwable $t) { echo "278: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("5 "); echo "279: no error\n"; } catch (Throwable $t) { echo "279: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("1.5"); echo "280: no error\n"; } catch (Throwable $t) { echo "280: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(new stdClass); echo "281: no error\n"; } catch (Throwable $t) { echo "281: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(new S); echo "282: no error\n"; } catch (Throwable $t) { echo "282: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values(); echo "283: no error\n"; } catch (Throwable $t) { echo "283: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values([1], 1); echo "284: no error\n"; } catch (Throwable $t) { echo "284: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = arsort($v0, 0); echo "285: no error\n"; } catch (Throwable $t) { echo "285: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = arsort($v0, 0); echo "286: no error\n"; } catch (Throwable $t) { echo "286: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = arsort($v0, 0); echo "287: no error\n"; } catch (Throwable $t) { echo "287: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = arsort($v0, 0); echo "288: no error\n"; } catch (Throwable $t) { echo "288: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = arsort($v0, 0); echo "289: no error\n"; } catch (Throwable $t) { echo "289: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = arsort($v0, 0); echo "290: no error\n"; } catch (Throwable $t) { echo "290: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = arsort($v0, 0); echo "291: no error\n"; } catch (Throwable $t) { echo "291: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = arsort($v0, 0); echo "292: no error\n"; } catch (Throwable $t) { echo "292: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = arsort($v0, 0); echo "293: no error\n"; } catch (Throwable $t) { echo "293: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = arsort($v0, 0); echo "294: no error\n"; } catch (Throwable $t) { echo "294: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = arsort($v0, 0); echo "295: no error\n"; } catch (Throwable $t) { echo "295: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = arsort($v0, 0); echo "296: no error\n"; } catch (Throwable $t) { echo "296: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = arsort($v0, 0); echo "297: no error\n"; } catch (Throwable $t) { echo "297: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = arsort($v0, 0); echo "298: no error\n"; } catch (Throwable $t) { echo "298: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = arsort($v0, 0); echo "299: no error\n"; } catch (Throwable $t) { echo "299: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = arsort($v0, 0); echo "300: no error\n"; } catch (Throwable $t) { echo "300: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = arsort($v0, 0); echo "301: no error\n"; } catch (Throwable $t) { echo "301: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = arsort($v0, 0); echo "302: no error\n"; } catch (Throwable $t) { echo "302: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, INF); echo "303: no error\n"; } catch (Throwable $t) { echo "303: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, NAN); echo "304: no error\n"; } catch (Throwable $t) { echo "304: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, 1e20); echo "305: no error\n"; } catch (Throwable $t) { echo "305: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, ""); echo "306: no error\n"; } catch (Throwable $t) { echo "306: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, "abc"); echo "307: no error\n"; } catch (Throwable $t) { echo "307: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, "5abc"); echo "308: no error\n"; } catch (Throwable $t) { echo "308: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, []); echo "309: no error\n"; } catch (Throwable $t) { echo "309: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, [1]); echo "310: no error\n"; } catch (Throwable $t) { echo "310: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, new stdClass); echo "311: no error\n"; } catch (Throwable $t) { echo "311: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, new S); echo "312: no error\n"; } catch (Throwable $t) { echo "312: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, 0, 1); echo "313: no error\n"; } catch (Throwable $t) { echo "313: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = asort($v0, 0); echo "314: no error\n"; } catch (Throwable $t) { echo "314: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = asort($v0, 0); echo "315: no error\n"; } catch (Throwable $t) { echo "315: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = asort($v0, 0); echo "316: no error\n"; } catch (Throwable $t) { echo "316: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = asort($v0, 0); echo "317: no error\n"; } catch (Throwable $t) { echo "317: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = asort($v0, 0); echo "318: no error\n"; } catch (Throwable $t) { echo "318: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = asort($v0, 0); echo "319: no error\n"; } catch (Throwable $t) { echo "319: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = asort($v0, 0); echo "320: no error\n"; } catch (Throwable $t) { echo "320: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = asort($v0, 0); echo "321: no error\n"; } catch (Throwable $t) { echo "321: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = asort($v0, 0); echo "322: no error\n"; } catch (Throwable $t) { echo "322: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = asort($v0, 0); echo "323: no error\n"; } catch (Throwable $t) { echo "323: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = asort($v0, 0); echo "324: no error\n"; } catch (Throwable $t) { echo "324: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = asort($v0, 0); echo "325: no error\n"; } catch (Throwable $t) { echo "325: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = asort($v0, 0); echo "326: no error\n"; } catch (Throwable $t) { echo "326: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = asort($v0, 0); echo "327: no error\n"; } catch (Throwable $t) { echo "327: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = asort($v0, 0); echo "328: no error\n"; } catch (Throwable $t) { echo "328: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = asort($v0, 0); echo "329: no error\n"; } catch (Throwable $t) { echo "329: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = asort($v0, 0); echo "330: no error\n"; } catch (Throwable $t) { echo "330: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = asort($v0, 0); echo "331: no error\n"; } catch (Throwable $t) { echo "331: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, INF); echo "332: no error\n"; } catch (Throwable $t) { echo "332: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, NAN); echo "333: no error\n"; } catch (Throwable $t) { echo "333: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, 1e20); echo "334: no error\n"; } catch (Throwable $t) { echo "334: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, ""); echo "335: no error\n"; } catch (Throwable $t) { echo "335: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, "abc"); echo "336: no error\n"; } catch (Throwable $t) { echo "336: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, "5abc"); echo "337: no error\n"; } catch (Throwable $t) { echo "337: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, []); echo "338: no error\n"; } catch (Throwable $t) { echo "338: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, [1]); echo "339: no error\n"; } catch (Throwable $t) { echo "339: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, new stdClass); echo "340: no error\n"; } catch (Throwable $t) { echo "340: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, new S); echo "341: no error\n"; } catch (Throwable $t) { echo "341: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, 0, 1); echo "342: no error\n"; } catch (Throwable $t) { echo "342: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = boolval(); echo "343: no error\n"; } catch (Throwable $t) { echo "343: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = boolval(1, 1); echo "344: no error\n"; } catch (Throwable $t) { echo "344: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil(""); echo "345: no error\n"; } catch (Throwable $t) { echo "345: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil("abc"); echo "346: no error\n"; } catch (Throwable $t) { echo "346: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil("5abc"); echo "347: no error\n"; } catch (Throwable $t) { echo "347: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil([]); echo "348: no error\n"; } catch (Throwable $t) { echo "348: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil([1]); echo "349: no error\n"; } catch (Throwable $t) { echo "349: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil(new stdClass); echo "350: no error\n"; } catch (Throwable $t) { echo "350: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil(new S); echo "351: no error\n"; } catch (Throwable $t) { echo "351: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil(); echo "352: no error\n"; } catch (Throwable $t) { echo "352: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil(1.5, 1); echo "353: no error\n"; } catch (Throwable $t) { echo "353: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(INF); echo "354: no error\n"; } catch (Throwable $t) { echo "354: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(NAN); echo "355: no error\n"; } catch (Throwable $t) { echo "355: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(1e20); echo "356: no error\n"; } catch (Throwable $t) { echo "356: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(""); echo "357: no error\n"; } catch (Throwable $t) { echo "357: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr("abc"); echo "358: no error\n"; } catch (Throwable $t) { echo "358: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr("5abc"); echo "359: no error\n"; } catch (Throwable $t) { echo "359: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr([]); echo "360: no error\n"; } catch (Throwable $t) { echo "360: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr([1]); echo "361: no error\n"; } catch (Throwable $t) { echo "361: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(new stdClass); echo "362: no error\n"; } catch (Throwable $t) { echo "362: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(new S); echo "363: no error\n"; } catch (Throwable $t) { echo "363: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(); echo "364: no error\n"; } catch (Throwable $t) { echo "364: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr(65, 1); echo "365: no error\n"; } catch (Throwable $t) { echo "365: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists([], false); echo "366: no error\n"; } catch (Throwable $t) { echo "366: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists([1], false); echo "367: no error\n"; } catch (Throwable $t) { echo "367: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists(new stdClass, false); echo "368: no error\n"; } catch (Throwable $t) { echo "368: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists("stdClass", []); echo "369: no error\n"; } catch (Throwable $t) { echo "369: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists("stdClass", [1]); echo "370: no error\n"; } catch (Throwable $t) { echo "370: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists("stdClass", new stdClass); echo "371: no error\n"; } catch (Throwable $t) { echo "371: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists("stdClass", new S); echo "372: no error\n"; } catch (Throwable $t) { echo "372: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists("stdClass", false, 1); echo "373: no error\n"; } catch (Throwable $t) { echo "373: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(null, false); echo "374: no error\n"; } catch (Throwable $t) { echo "374: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(false, false); echo "375: no error\n"; } catch (Throwable $t) { echo "375: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(true, false); echo "376: no error\n"; } catch (Throwable $t) { echo "376: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(0, false); echo "377: no error\n"; } catch (Throwable $t) { echo "377: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(-1, false); echo "378: no error\n"; } catch (Throwable $t) { echo "378: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(1.5, false); echo "379: no error\n"; } catch (Throwable $t) { echo "379: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(INF, false); echo "380: no error\n"; } catch (Throwable $t) { echo "380: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(NAN, false); echo "381: no error\n"; } catch (Throwable $t) { echo "381: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(1e20, false); echo "382: no error\n"; } catch (Throwable $t) { echo "382: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements([], false); echo "383: no error\n"; } catch (Throwable $t) { echo "383: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements([1], false); echo "384: no error\n"; } catch (Throwable $t) { echo "384: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements("stdClass", []); echo "385: no error\n"; } catch (Throwable $t) { echo "385: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements("stdClass", [1]); echo "386: no error\n"; } catch (Throwable $t) { echo "386: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements("stdClass", new stdClass); echo "387: no error\n"; } catch (Throwable $t) { echo "387: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements("stdClass", new S); echo "388: no error\n"; } catch (Throwable $t) { echo "388: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements("stdClass", false, 1); echo "389: no error\n"; } catch (Throwable $t) { echo "389: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(null, false); echo "390: no error\n"; } catch (Throwable $t) { echo "390: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(false, false); echo "391: no error\n"; } catch (Throwable $t) { echo "391: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(true, false); echo "392: no error\n"; } catch (Throwable $t) { echo "392: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(0, false); echo "393: no error\n"; } catch (Throwable $t) { echo "393: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(-1, false); echo "394: no error\n"; } catch (Throwable $t) { echo "394: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(1.5, false); echo "395: no error\n"; } catch (Throwable $t) { echo "395: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(INF, false); echo "396: no error\n"; } catch (Throwable $t) { echo "396: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(NAN, false); echo "397: no error\n"; } catch (Throwable $t) { echo "397: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(1e20, false); echo "398: no error\n"; } catch (Throwable $t) { echo "398: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents([], false); echo "399: no error\n"; } catch (Throwable $t) { echo "399: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents([1], false); echo "400: no error\n"; } catch (Throwable $t) { echo "400: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents("stdClass", []); echo "401: no error\n"; } catch (Throwable $t) { echo "401: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents("stdClass", [1]); echo "402: no error\n"; } catch (Throwable $t) { echo "402: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents("stdClass", new stdClass); echo "403: no error\n"; } catch (Throwable $t) { echo "403: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents("stdClass", new S); echo "404: no error\n"; } catch (Throwable $t) { echo "404: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents("stdClass", false, 1); echo "405: no error\n"; } catch (Throwable $t) { echo "405: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(null, false); echo "406: no error\n"; } catch (Throwable $t) { echo "406: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(false, false); echo "407: no error\n"; } catch (Throwable $t) { echo "407: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(true, false); echo "408: no error\n"; } catch (Throwable $t) { echo "408: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(0, false); echo "409: no error\n"; } catch (Throwable $t) { echo "409: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(-1, false); echo "410: no error\n"; } catch (Throwable $t) { echo "410: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(1.5, false); echo "411: no error\n"; } catch (Throwable $t) { echo "411: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(INF, false); echo "412: no error\n"; } catch (Throwable $t) { echo "412: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(NAN, false); echo "413: no error\n"; } catch (Throwable $t) { echo "413: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(1e20, false); echo "414: no error\n"; } catch (Throwable $t) { echo "414: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses([], false); echo "415: no error\n"; } catch (Throwable $t) { echo "415: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses([1], false); echo "416: no error\n"; } catch (Throwable $t) { echo "416: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses("stdClass", []); echo "417: no error\n"; } catch (Throwable $t) { echo "417: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses("stdClass", [1]); echo "418: no error\n"; } catch (Throwable $t) { echo "418: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses("stdClass", new stdClass); echo "419: no error\n"; } catch (Throwable $t) { echo "419: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses("stdClass", new S); echo "420: no error\n"; } catch (Throwable $t) { echo "420: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses("stdClass", false, 1); echo "421: no error\n"; } catch (Throwable $t) { echo "421: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(null, 0); echo "422: no error\n"; } catch (Throwable $t) { echo "422: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(false, 0); echo "423: no error\n"; } catch (Throwable $t) { echo "423: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(true, 0); echo "424: no error\n"; } catch (Throwable $t) { echo "424: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(0, 0); echo "425: no error\n"; } catch (Throwable $t) { echo "425: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(-1, 0); echo "426: no error\n"; } catch (Throwable $t) { echo "426: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(1.5, 0); echo "427: no error\n"; } catch (Throwable $t) { echo "427: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(INF, 0); echo "428: no error\n"; } catch (Throwable $t) { echo "428: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(NAN, 0); echo "429: no error\n"; } catch (Throwable $t) { echo "429: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(1e20, 0); echo "430: no error\n"; } catch (Throwable $t) { echo "430: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("", 0); echo "431: no error\n"; } catch (Throwable $t) { echo "431: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("abc", 0); echo "432: no error\n"; } catch (Throwable $t) { echo "432: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("5", 0); echo "433: no error\n"; } catch (Throwable $t) { echo "433: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("5abc", 0); echo "434: no error\n"; } catch (Throwable $t) { echo "434: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(" 5", 0); echo "435: no error\n"; } catch (Throwable $t) { echo "435: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("5 ", 0); echo "436: no error\n"; } catch (Throwable $t) { echo "436: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("1.5", 0); echo "437: no error\n"; } catch (Throwable $t) { echo "437: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(new stdClass, 0); echo "438: no error\n"; } catch (Throwable $t) { echo "438: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(new S, 0); echo "439: no error\n"; } catch (Throwable $t) { echo "439: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], -1); echo "440: no error\n"; } catch (Throwable $t) { echo "440: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], INF); echo "441: no error\n"; } catch (Throwable $t) { echo "441: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], NAN); echo "442: no error\n"; } catch (Throwable $t) { echo "442: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], 1e20); echo "443: no error\n"; } catch (Throwable $t) { echo "443: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], ""); echo "444: no error\n"; } catch (Throwable $t) { echo "444: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], "abc"); echo "445: no error\n"; } catch (Throwable $t) { echo "445: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], "5"); echo "446: no error\n"; } catch (Throwable $t) { echo "446: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], "5abc"); echo "447: no error\n"; } catch (Throwable $t) { echo "447: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], " 5"); echo "448: no error\n"; } catch (Throwable $t) { echo "448: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], "5 "); echo "449: no error\n"; } catch (Throwable $t) { echo "449: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], []); echo "450: no error\n"; } catch (Throwable $t) { echo "450: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], [1]); echo "451: no error\n"; } catch (Throwable $t) { echo "451: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], new stdClass); echo "452: no error\n"; } catch (Throwable $t) { echo "452: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], new S); echo "453: no error\n"; } catch (Throwable $t) { echo "453: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], 0, 1); echo "454: no error\n"; } catch (Throwable $t) { echo "454: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(null); echo "455: no error\n"; } catch (Throwable $t) { echo "455: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(false); echo "456: no error\n"; } catch (Throwable $t) { echo "456: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(true); echo "457: no error\n"; } catch (Throwable $t) { echo "457: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(0); echo "458: no error\n"; } catch (Throwable $t) { echo "458: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(-1); echo "459: no error\n"; } catch (Throwable $t) { echo "459: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(1.5); echo "460: no error\n"; } catch (Throwable $t) { echo "460: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(INF); echo "461: no error\n"; } catch (Throwable $t) { echo "461: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(NAN); echo "462: no error\n"; } catch (Throwable $t) { echo "462: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(1e20); echo "463: no error\n"; } catch (Throwable $t) { echo "463: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(""); echo "464: no error\n"; } catch (Throwable $t) { echo "464: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("abc"); echo "465: no error\n"; } catch (Throwable $t) { echo "465: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("5"); echo "466: no error\n"; } catch (Throwable $t) { echo "466: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("5abc"); echo "467: no error\n"; } catch (Throwable $t) { echo "467: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(" 5"); echo "468: no error\n"; } catch (Throwable $t) { echo "468: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("5 "); echo "469: no error\n"; } catch (Throwable $t) { echo "469: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("1.5"); echo "470: no error\n"; } catch (Throwable $t) { echo "470: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current(); echo "471: no error\n"; } catch (Throwable $t) { echo "471: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current([1], 1); echo "472: no error\n"; } catch (Throwable $t) { echo "472: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = end($v0); echo "473: no error\n"; } catch (Throwable $t) { echo "473: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = end($v0); echo "474: no error\n"; } catch (Throwable $t) { echo "474: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = end($v0); echo "475: no error\n"; } catch (Throwable $t) { echo "475: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = end($v0); echo "476: no error\n"; } catch (Throwable $t) { echo "476: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = end($v0); echo "477: no error\n"; } catch (Throwable $t) { echo "477: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = end($v0); echo "478: no error\n"; } catch (Throwable $t) { echo "478: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = end($v0); echo "479: no error\n"; } catch (Throwable $t) { echo "479: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = end($v0); echo "480: no error\n"; } catch (Throwable $t) { echo "480: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = end($v0); echo "481: no error\n"; } catch (Throwable $t) { echo "481: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = end($v0); echo "482: no error\n"; } catch (Throwable $t) { echo "482: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = end($v0); echo "483: no error\n"; } catch (Throwable $t) { echo "483: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = end($v0); echo "484: no error\n"; } catch (Throwable $t) { echo "484: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = end($v0); echo "485: no error\n"; } catch (Throwable $t) { echo "485: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = end($v0); echo "486: no error\n"; } catch (Throwable $t) { echo "486: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = end($v0); echo "487: no error\n"; } catch (Throwable $t) { echo "487: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = end($v0); echo "488: no error\n"; } catch (Throwable $t) { echo "488: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = end(); echo "489: no error\n"; } catch (Throwable $t) { echo "489: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = end($v0, 1); echo "490: no error\n"; } catch (Throwable $t) { echo "490: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists([], false); echo "491: no error\n"; } catch (Throwable $t) { echo "491: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists([1], false); echo "492: no error\n"; } catch (Throwable $t) { echo "492: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists(new stdClass, false); echo "493: no error\n"; } catch (Throwable $t) { echo "493: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists("stdClass", []); echo "494: no error\n"; } catch (Throwable $t) { echo "494: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists("stdClass", [1]); echo "495: no error\n"; } catch (Throwable $t) { echo "495: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists("stdClass", new stdClass); echo "496: no error\n"; } catch (Throwable $t) { echo "496: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists("stdClass", new S); echo "497: no error\n"; } catch (Throwable $t) { echo "497: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists("stdClass", false, 1); echo "498: no error\n"; } catch (Throwable $t) { echo "498: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(false, "a,b", 2); echo "499: no error\n"; } catch (Throwable $t) { echo "499: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode("", "a,b", 2); echo "500: no error\n"; } catch (Throwable $t) { echo "500: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode([], "a,b", 2); echo "501: no error\n"; } catch (Throwable $t) { echo "501: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode([1], "a,b", 2); echo "502: no error\n"; } catch (Throwable $t) { echo "502: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(new stdClass, "a,b", 2); echo "503: no error\n"; } catch (Throwable $t) { echo "503: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", [], 2); echo "504: no error\n"; } catch (Throwable $t) { echo "504: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", [1], 2); echo "505: no error\n"; } catch (Throwable $t) { echo "505: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", new stdClass, 2); echo "506: no error\n"; } catch (Throwable $t) { echo "506: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", INF); echo "507: no error\n"; } catch (Throwable $t) { echo "507: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", NAN); echo "508: no error\n"; } catch (Throwable $t) { echo "508: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", 1e20); echo "509: no error\n"; } catch (Throwable $t) { echo "509: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", ""); echo "510: no error\n"; } catch (Throwable $t) { echo "510: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", "abc"); echo "511: no error\n"; } catch (Throwable $t) { echo "511: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", "5abc"); echo "512: no error\n"; } catch (Throwable $t) { echo "512: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", []); echo "513: no error\n"; } catch (Throwable $t) { echo "513: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", [1]); echo "514: no error\n"; } catch (Throwable $t) { echo "514: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", new stdClass); echo "515: no error\n"; } catch (Throwable $t) { echo "515: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", new S); echo "516: no error\n"; } catch (Throwable $t) { echo "516: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", 2, 1); echo "517: no error\n"; } catch (Throwable $t) { echo "517: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv("", 2); echo "518: no error\n"; } catch (Throwable $t) { echo "518: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv("abc", 2); echo "519: no error\n"; } catch (Throwable $t) { echo "519: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv("5abc", 2); echo "520: no error\n"; } catch (Throwable $t) { echo "520: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv([], 2); echo "521: no error\n"; } catch (Throwable $t) { echo "521: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv([1], 2); echo "522: no error\n"; } catch (Throwable $t) { echo "522: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(new stdClass, 2); echo "523: no error\n"; } catch (Throwable $t) { echo "523: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(new S, 2); echo "524: no error\n"; } catch (Throwable $t) { echo "524: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, ""); echo "525: no error\n"; } catch (Throwable $t) { echo "525: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, "abc"); echo "526: no error\n"; } catch (Throwable $t) { echo "526: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, "5abc"); echo "527: no error\n"; } catch (Throwable $t) { echo "527: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, []); echo "528: no error\n"; } catch (Throwable $t) { echo "528: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, [1]); echo "529: no error\n"; } catch (Throwable $t) { echo "529: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, new stdClass); echo "530: no error\n"; } catch (Throwable $t) { echo "530: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, new S); echo "531: no error\n"; } catch (Throwable $t) { echo "531: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1); echo "532: no error\n"; } catch (Throwable $t) { echo "532: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, 2, 1); echo "533: no error\n"; } catch (Throwable $t) { echo "533: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floatval(); echo "534: no error\n"; } catch (Throwable $t) { echo "534: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floatval(1, 1); echo "535: no error\n"; } catch (Throwable $t) { echo "535: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor(""); echo "536: no error\n"; } catch (Throwable $t) { echo "536: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor("abc"); echo "537: no error\n"; } catch (Throwable $t) { echo "537: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor("5abc"); echo "538: no error\n"; } catch (Throwable $t) { echo "538: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor([]); echo "539: no error\n"; } catch (Throwable $t) { echo "539: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor([1]); echo "540: no error\n"; } catch (Throwable $t) { echo "540: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor(new stdClass); echo "541: no error\n"; } catch (Throwable $t) { echo "541: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor(new S); echo "542: no error\n"; } catch (Throwable $t) { echo "542: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor(); echo "543: no error\n"; } catch (Throwable $t) { echo "543: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor(1.5, 1); echo "544: no error\n"; } catch (Throwable $t) { echo "544: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod("", 2); echo "545: no error\n"; } catch (Throwable $t) { echo "545: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod("abc", 2); echo "546: no error\n"; } catch (Throwable $t) { echo "546: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod("5abc", 2); echo "547: no error\n"; } catch (Throwable $t) { echo "547: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod([], 2); echo "548: no error\n"; } catch (Throwable $t) { echo "548: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod([1], 2); echo "549: no error\n"; } catch (Throwable $t) { echo "549: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(new stdClass, 2); echo "550: no error\n"; } catch (Throwable $t) { echo "550: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(new S, 2); echo "551: no error\n"; } catch (Throwable $t) { echo "551: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, ""); echo "552: no error\n"; } catch (Throwable $t) { echo "552: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, "abc"); echo "553: no error\n"; } catch (Throwable $t) { echo "553: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, "5abc"); echo "554: no error\n"; } catch (Throwable $t) { echo "554: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, []); echo "555: no error\n"; } catch (Throwable $t) { echo "555: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, [1]); echo "556: no error\n"; } catch (Throwable $t) { echo "556: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, new stdClass); echo "557: no error\n"; } catch (Throwable $t) { echo "557: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, new S); echo "558: no error\n"; } catch (Throwable $t) { echo "558: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1); echo "559: no error\n"; } catch (Throwable $t) { echo "559: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, 2, 1); echo "560: no error\n"; } catch (Throwable $t) { echo "560: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gc_disable(1); echo "561: no error\n"; } catch (Throwable $t) { echo "561: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gc_enable(1); echo "562: no error\n"; } catch (Throwable $t) { echo "562: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gc_enabled(1); echo "563: no error\n"; } catch (Throwable $t) { echo "563: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gc_status(1); echo "564: no error\n"; } catch (Throwable $t) { echo "564: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(null); echo "565: no error\n"; } catch (Throwable $t) { echo "565: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(false); echo "566: no error\n"; } catch (Throwable $t) { echo "566: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(true); echo "567: no error\n"; } catch (Throwable $t) { echo "567: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(0); echo "568: no error\n"; } catch (Throwable $t) { echo "568: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(-1); echo "569: no error\n"; } catch (Throwable $t) { echo "569: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(1.5); echo "570: no error\n"; } catch (Throwable $t) { echo "570: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(INF); echo "571: no error\n"; } catch (Throwable $t) { echo "571: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(NAN); echo "572: no error\n"; } catch (Throwable $t) { echo "572: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(1e20); echo "573: no error\n"; } catch (Throwable $t) { echo "573: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(""); echo "574: no error\n"; } catch (Throwable $t) { echo "574: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("abc"); echo "575: no error\n"; } catch (Throwable $t) { echo "575: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("5"); echo "576: no error\n"; } catch (Throwable $t) { echo "576: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("5abc"); echo "577: no error\n"; } catch (Throwable $t) { echo "577: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(" 5"); echo "578: no error\n"; } catch (Throwable $t) { echo "578: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("5 "); echo "579: no error\n"; } catch (Throwable $t) { echo "579: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("1.5"); echo "580: no error\n"; } catch (Throwable $t) { echo "580: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class([]); echo "581: no error\n"; } catch (Throwable $t) { echo "581: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class([1]); echo "582: no error\n"; } catch (Throwable $t) { echo "582: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(); echo "583: no error\n"; } catch (Throwable $t) { echo "583: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class(new stdClass, 1); echo "584: no error\n"; } catch (Throwable $t) { echo "584: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(null); echo "585: no error\n"; } catch (Throwable $t) { echo "585: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(false); echo "586: no error\n"; } catch (Throwable $t) { echo "586: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(true); echo "587: no error\n"; } catch (Throwable $t) { echo "587: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(0); echo "588: no error\n"; } catch (Throwable $t) { echo "588: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(-1); echo "589: no error\n"; } catch (Throwable $t) { echo "589: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(1.5); echo "590: no error\n"; } catch (Throwable $t) { echo "590: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(INF); echo "591: no error\n"; } catch (Throwable $t) { echo "591: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(NAN); echo "592: no error\n"; } catch (Throwable $t) { echo "592: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(1e20); echo "593: no error\n"; } catch (Throwable $t) { echo "593: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(""); echo "594: no error\n"; } catch (Throwable $t) { echo "594: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("abc"); echo "595: no error\n"; } catch (Throwable $t) { echo "595: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("5"); echo "596: no error\n"; } catch (Throwable $t) { echo "596: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("5abc"); echo "597: no error\n"; } catch (Throwable $t) { echo "597: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(" 5"); echo "598: no error\n"; } catch (Throwable $t) { echo "598: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("5 "); echo "599: no error\n"; } catch (Throwable $t) { echo "599: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("1.5"); echo "600: no error\n"; } catch (Throwable $t) { echo "600: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods([]); echo "601: no error\n"; } catch (Throwable $t) { echo "601: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods([1]); echo "602: no error\n"; } catch (Throwable $t) { echo "602: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods(); echo "603: no error\n"; } catch (Throwable $t) { echo "603: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("stdClass", 1); echo "604: no error\n"; } catch (Throwable $t) { echo "604: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_debug_type(); echo "605: no error\n"; } catch (Throwable $t) { echo "605: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_debug_type(1, 1); echo "606: no error\n"; } catch (Throwable $t) { echo "606: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_declared_classes(1); echo "607: no error\n"; } catch (Throwable $t) { echo "607: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(null); echo "608: no error\n"; } catch (Throwable $t) { echo "608: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(false); echo "609: no error\n"; } catch (Throwable $t) { echo "609: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(true); echo "610: no error\n"; } catch (Throwable $t) { echo "610: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(0); echo "611: no error\n"; } catch (Throwable $t) { echo "611: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(-1); echo "612: no error\n"; } catch (Throwable $t) { echo "612: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(1.5); echo "613: no error\n"; } catch (Throwable $t) { echo "613: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(INF); echo "614: no error\n"; } catch (Throwable $t) { echo "614: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(NAN); echo "615: no error\n"; } catch (Throwable $t) { echo "615: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(1e20); echo "616: no error\n"; } catch (Throwable $t) { echo "616: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(""); echo "617: no error\n"; } catch (Throwable $t) { echo "617: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("abc"); echo "618: no error\n"; } catch (Throwable $t) { echo "618: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("5"); echo "619: no error\n"; } catch (Throwable $t) { echo "619: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("5abc"); echo "620: no error\n"; } catch (Throwable $t) { echo "620: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(" 5"); echo "621: no error\n"; } catch (Throwable $t) { echo "621: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("5 "); echo "622: no error\n"; } catch (Throwable $t) { echo "622: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("1.5"); echo "623: no error\n"; } catch (Throwable $t) { echo "623: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars([]); echo "624: no error\n"; } catch (Throwable $t) { echo "624: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars([1]); echo "625: no error\n"; } catch (Throwable $t) { echo "625: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(); echo "626: no error\n"; } catch (Throwable $t) { echo "626: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars(new stdClass, 1); echo "627: no error\n"; } catch (Throwable $t) { echo "627: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(null); echo "628: no error\n"; } catch (Throwable $t) { echo "628: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(false); echo "629: no error\n"; } catch (Throwable $t) { echo "629: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(true); echo "630: no error\n"; } catch (Throwable $t) { echo "630: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(0); echo "631: no error\n"; } catch (Throwable $t) { echo "631: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(-1); echo "632: no error\n"; } catch (Throwable $t) { echo "632: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(1.5); echo "633: no error\n"; } catch (Throwable $t) { echo "633: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(INF); echo "634: no error\n"; } catch (Throwable $t) { echo "634: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(NAN); echo "635: no error\n"; } catch (Throwable $t) { echo "635: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(1e20); echo "636: no error\n"; } catch (Throwable $t) { echo "636: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(""); echo "637: no error\n"; } catch (Throwable $t) { echo "637: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("abc"); echo "638: no error\n"; } catch (Throwable $t) { echo "638: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("5"); echo "639: no error\n"; } catch (Throwable $t) { echo "639: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("5abc"); echo "640: no error\n"; } catch (Throwable $t) { echo "640: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(" 5"); echo "641: no error\n"; } catch (Throwable $t) { echo "641: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("5 "); echo "642: no error\n"; } catch (Throwable $t) { echo "642: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("1.5"); echo "643: no error\n"; } catch (Throwable $t) { echo "643: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class([]); echo "644: no error\n"; } catch (Throwable $t) { echo "644: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class([1]); echo "645: no error\n"; } catch (Throwable $t) { echo "645: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class(new stdClass, 1); echo "646: no error\n"; } catch (Throwable $t) { echo "646: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gettype(); echo "647: no error\n"; } catch (Throwable $t) { echo "647: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = gettype(1, 1); echo "648: no error\n"; } catch (Throwable $t) { echo "648: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars([], 3, "UTF-8", true); echo "649: no error\n"; } catch (Throwable $t) { echo "649: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars([1], 3, "UTF-8", true); echo "650: no error\n"; } catch (Throwable $t) { echo "650: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars(new stdClass, 3, "UTF-8", true); echo "651: no error\n"; } catch (Throwable $t) { echo "651: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", INF, "UTF-8", true); echo "652: no error\n"; } catch (Throwable $t) { echo "652: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", NAN, "UTF-8", true); echo "653: no error\n"; } catch (Throwable $t) { echo "653: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 1e20, "UTF-8", true); echo "654: no error\n"; } catch (Throwable $t) { echo "654: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "", "UTF-8", true); echo "655: no error\n"; } catch (Throwable $t) { echo "655: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "abc", "UTF-8", true); echo "656: no error\n"; } catch (Throwable $t) { echo "656: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "5abc", "UTF-8", true); echo "657: no error\n"; } catch (Throwable $t) { echo "657: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", [], "UTF-8", true); echo "658: no error\n"; } catch (Throwable $t) { echo "658: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", [1], "UTF-8", true); echo "659: no error\n"; } catch (Throwable $t) { echo "659: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", new stdClass, "UTF-8", true); echo "660: no error\n"; } catch (Throwable $t) { echo "660: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", new S, "UTF-8", true); echo "661: no error\n"; } catch (Throwable $t) { echo "661: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, [], true); echo "662: no error\n"; } catch (Throwable $t) { echo "662: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, [1], true); echo "663: no error\n"; } catch (Throwable $t) { echo "663: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, new stdClass, true); echo "664: no error\n"; } catch (Throwable $t) { echo "664: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, "UTF-8", []); echo "665: no error\n"; } catch (Throwable $t) { echo "665: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, "UTF-8", [1]); echo "666: no error\n"; } catch (Throwable $t) { echo "666: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, "UTF-8", new stdClass); echo "667: no error\n"; } catch (Throwable $t) { echo "667: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, "UTF-8", new S); echo "668: no error\n"; } catch (Throwable $t) { echo "668: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, "UTF-8", true, 1); echo "669: no error\n"; } catch (Throwable $t) { echo "669: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode([], [1]); echo "670: no error\n"; } catch (Throwable $t) { echo "670: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode([1], [1]); echo "671: no error\n"; } catch (Throwable $t) { echo "671: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(new stdClass, [1]); echo "672: no error\n"; } catch (Throwable $t) { echo "672: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", null); echo "673: no error\n"; } catch (Throwable $t) { echo "673: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", false); echo "674: no error\n"; } catch (Throwable $t) { echo "674: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", true); echo "675: no error\n"; } catch (Throwable $t) { echo "675: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", 0); echo "676: no error\n"; } catch (Throwable $t) { echo "676: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", -1); echo "677: no error\n"; } catch (Throwable $t) { echo "677: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", 1.5); echo "678: no error\n"; } catch (Throwable $t) { echo "678: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", INF); echo "679: no error\n"; } catch (Throwable $t) { echo "679: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", NAN); echo "680: no error\n"; } catch (Throwable $t) { echo "680: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", 1e20); echo "681: no error\n"; } catch (Throwable $t) { echo "681: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", ""); echo "682: no error\n"; } catch (Throwable $t) { echo "682: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "abc"); echo "683: no error\n"; } catch (Throwable $t) { echo "683: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "5"); echo "684: no error\n"; } catch (Throwable $t) { echo "684: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "5abc"); echo "685: no error\n"; } catch (Throwable $t) { echo "685: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", " 5"); echo "686: no error\n"; } catch (Throwable $t) { echo "686: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "5 "); echo "687: no error\n"; } catch (Throwable $t) { echo "687: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "1.5"); echo "688: no error\n"; } catch (Throwable $t) { echo "688: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", new stdClass); echo "689: no error\n"; } catch (Throwable $t) { echo "689: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", new S); echo "690: no error\n"; } catch (Throwable $t) { echo "690: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(","); echo "691: no error\n"; } catch (Throwable $t) { echo "691: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", [1], 1); echo "692: no error\n"; } catch (Throwable $t) { echo "692: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, null, false); echo "693: no error\n"; } catch (Throwable $t) { echo "693: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, false, false); echo "694: no error\n"; } catch (Throwable $t) { echo "694: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, true, false); echo "695: no error\n"; } catch (Throwable $t) { echo "695: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, 0, false); echo "696: no error\n"; } catch (Throwable $t) { echo "696: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, -1, false); echo "697: no error\n"; } catch (Throwable $t) { echo "697: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, 1.5, false); echo "698: no error\n"; } catch (Throwable $t) { echo "698: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, INF, false); echo "699: no error\n"; } catch (Throwable $t) { echo "699: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, NAN, false); echo "700: no error\n"; } catch (Throwable $t) { echo "700: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, 1e20, false); echo "701: no error\n"; } catch (Throwable $t) { echo "701: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "", false); echo "702: no error\n"; } catch (Throwable $t) { echo "702: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "abc", false); echo "703: no error\n"; } catch (Throwable $t) { echo "703: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "5", false); echo "704: no error\n"; } catch (Throwable $t) { echo "704: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "5abc", false); echo "705: no error\n"; } catch (Throwable $t) { echo "705: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, " 5", false); echo "706: no error\n"; } catch (Throwable $t) { echo "706: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "5 ", false); echo "707: no error\n"; } catch (Throwable $t) { echo "707: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "1.5", false); echo "708: no error\n"; } catch (Throwable $t) { echo "708: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, new stdClass, false); echo "709: no error\n"; } catch (Throwable $t) { echo "709: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, new S, false); echo "710: no error\n"; } catch (Throwable $t) { echo "710: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, [1], []); echo "711: no error\n"; } catch (Throwable $t) { echo "711: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, [1], [1]); echo "712: no error\n"; } catch (Throwable $t) { echo "712: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, [1], new stdClass); echo "713: no error\n"; } catch (Throwable $t) { echo "713: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, [1], new S); echo "714: no error\n"; } catch (Throwable $t) { echo "714: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, [1], false, 1); echo "715: no error\n"; } catch (Throwable $t) { echo "715: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(INF, 1); echo "716: no error\n"; } catch (Throwable $t) { echo "716: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(NAN, 1); echo "717: no error\n"; } catch (Throwable $t) { echo "717: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1e20, 1); echo "718: no error\n"; } catch (Throwable $t) { echo "718: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv("", 1); echo "719: no error\n"; } catch (Throwable $t) { echo "719: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv("abc", 1); echo "720: no error\n"; } catch (Throwable $t) { echo "720: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv("5abc", 1); echo "721: no error\n"; } catch (Throwable $t) { echo "721: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv([], 1); echo "722: no error\n"; } catch (Throwable $t) { echo "722: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv([1], 1); echo "723: no error\n"; } catch (Throwable $t) { echo "723: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(new stdClass, 1); echo "724: no error\n"; } catch (Throwable $t) { echo "724: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(new S, 1); echo "725: no error\n"; } catch (Throwable $t) { echo "725: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, false); echo "726: no error\n"; } catch (Throwable $t) { echo "726: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, 0); echo "727: no error\n"; } catch (Throwable $t) { echo "727: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, INF); echo "728: no error\n"; } catch (Throwable $t) { echo "728: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, NAN); echo "729: no error\n"; } catch (Throwable $t) { echo "729: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, 1e20); echo "730: no error\n"; } catch (Throwable $t) { echo "730: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, ""); echo "731: no error\n"; } catch (Throwable $t) { echo "731: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, "abc"); echo "732: no error\n"; } catch (Throwable $t) { echo "732: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, "5abc"); echo "733: no error\n"; } catch (Throwable $t) { echo "733: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, []); echo "734: no error\n"; } catch (Throwable $t) { echo "734: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, [1]); echo "735: no error\n"; } catch (Throwable $t) { echo "735: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, new stdClass); echo "736: no error\n"; } catch (Throwable $t) { echo "736: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, new S); echo "737: no error\n"; } catch (Throwable $t) { echo "737: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1); echo "738: no error\n"; } catch (Throwable $t) { echo "738: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, 1, 1); echo "739: no error\n"; } catch (Throwable $t) { echo "739: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists([], false); echo "740: no error\n"; } catch (Throwable $t) { echo "740: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists([1], false); echo "741: no error\n"; } catch (Throwable $t) { echo "741: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists(new stdClass, false); echo "742: no error\n"; } catch (Throwable $t) { echo "742: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists("Countable", []); echo "743: no error\n"; } catch (Throwable $t) { echo "743: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists("Countable", [1]); echo "744: no error\n"; } catch (Throwable $t) { echo "744: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists("Countable", new stdClass); echo "745: no error\n"; } catch (Throwable $t) { echo "745: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists("Countable", new S); echo "746: no error\n"; } catch (Throwable $t) { echo "746: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists("Countable", false, 1); echo "747: no error\n"; } catch (Throwable $t) { echo "747: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, INF); echo "748: no error\n"; } catch (Throwable $t) { echo "748: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, NAN); echo "749: no error\n"; } catch (Throwable $t) { echo "749: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, 1e20); echo "750: no error\n"; } catch (Throwable $t) { echo "750: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, ""); echo "751: no error\n"; } catch (Throwable $t) { echo "751: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, "abc"); echo "752: no error\n"; } catch (Throwable $t) { echo "752: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, "5abc"); echo "753: no error\n"; } catch (Throwable $t) { echo "753: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, []); echo "754: no error\n"; } catch (Throwable $t) { echo "754: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, [1]); echo "755: no error\n"; } catch (Throwable $t) { echo "755: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, new stdClass); echo "756: no error\n"; } catch (Throwable $t) { echo "756: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, new S); echo "757: no error\n"; } catch (Throwable $t) { echo "757: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, 10, 1); echo "758: no error\n"; } catch (Throwable $t) { echo "758: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, [], false); echo "759: no error\n"; } catch (Throwable $t) { echo "759: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, [1], false); echo "760: no error\n"; } catch (Throwable $t) { echo "760: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, new stdClass, false); echo "761: no error\n"; } catch (Throwable $t) { echo "761: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, "stdClass", []); echo "762: no error\n"; } catch (Throwable $t) { echo "762: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, "stdClass", [1]); echo "763: no error\n"; } catch (Throwable $t) { echo "763: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, "stdClass", new stdClass); echo "764: no error\n"; } catch (Throwable $t) { echo "764: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, "stdClass", new S); echo "765: no error\n"; } catch (Throwable $t) { echo "765: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, "stdClass", false, 1); echo "766: no error\n"; } catch (Throwable $t) { echo "766: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_array(); echo "767: no error\n"; } catch (Throwable $t) { echo "767: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_array(1, 1); echo "768: no error\n"; } catch (Throwable $t) { echo "768: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_bool(); echo "769: no error\n"; } catch (Throwable $t) { echo "769: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_bool(1, 1); echo "770: no error\n"; } catch (Throwable $t) { echo "770: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_countable(); echo "771: no error\n"; } catch (Throwable $t) { echo "771: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_countable(1, 1); echo "772: no error\n"; } catch (Throwable $t) { echo "772: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite(""); echo "773: no error\n"; } catch (Throwable $t) { echo "773: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite("abc"); echo "774: no error\n"; } catch (Throwable $t) { echo "774: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite("5abc"); echo "775: no error\n"; } catch (Throwable $t) { echo "775: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite([]); echo "776: no error\n"; } catch (Throwable $t) { echo "776: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite([1]); echo "777: no error\n"; } catch (Throwable $t) { echo "777: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite(new stdClass); echo "778: no error\n"; } catch (Throwable $t) { echo "778: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite(new S); echo "779: no error\n"; } catch (Throwable $t) { echo "779: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite(); echo "780: no error\n"; } catch (Throwable $t) { echo "780: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite(1.5, 1); echo "781: no error\n"; } catch (Throwable $t) { echo "781: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_float(); echo "782: no error\n"; } catch (Throwable $t) { echo "782: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_float(1, 1); echo "783: no error\n"; } catch (Throwable $t) { echo "783: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_int(); echo "784: no error\n"; } catch (Throwable $t) { echo "784: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_int(1, 1); echo "785: no error\n"; } catch (Throwable $t) { echo "785: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_iterable(); echo "786: no error\n"; } catch (Throwable $t) { echo "786: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_iterable(1, 1); echo "787: no error\n"; } catch (Throwable $t) { echo "787: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_numeric(); echo "788: no error\n"; } catch (Throwable $t) { echo "788: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_numeric(1, 1); echo "789: no error\n"; } catch (Throwable $t) { echo "789: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_object(); echo "790: no error\n"; } catch (Throwable $t) { echo "790: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_object(1, 1); echo "791: no error\n"; } catch (Throwable $t) { echo "791: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_string(); echo "792: no error\n"; } catch (Throwable $t) { echo "792: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_string(1, 1); echo "793: no error\n"; } catch (Throwable $t) { echo "793: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, [], false); echo "794: no error\n"; } catch (Throwable $t) { echo "794: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, [1], false); echo "795: no error\n"; } catch (Throwable $t) { echo "795: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, new stdClass, false); echo "796: no error\n"; } catch (Throwable $t) { echo "796: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, "stdClass", []); echo "797: no error\n"; } catch (Throwable $t) { echo "797: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, "stdClass", [1]); echo "798: no error\n"; } catch (Throwable $t) { echo "798: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, "stdClass", new stdClass); echo "799: no error\n"; } catch (Throwable $t) { echo "799: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, "stdClass", new S); echo "800: no error\n"; } catch (Throwable $t) { echo "800: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, "stdClass", false, 1); echo "801: no error\n"; } catch (Throwable $t) { echo "801: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, INF, 512); echo "802: no error\n"; } catch (Throwable $t) { echo "802: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, NAN, 512); echo "803: no error\n"; } catch (Throwable $t) { echo "803: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 1e20, 512); echo "804: no error\n"; } catch (Throwable $t) { echo "804: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "", 512); echo "805: no error\n"; } catch (Throwable $t) { echo "805: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "abc", 512); echo "806: no error\n"; } catch (Throwable $t) { echo "806: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "5abc", 512); echo "807: no error\n"; } catch (Throwable $t) { echo "807: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, [], 512); echo "808: no error\n"; } catch (Throwable $t) { echo "808: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, [1], 512); echo "809: no error\n"; } catch (Throwable $t) { echo "809: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, new stdClass, 512); echo "810: no error\n"; } catch (Throwable $t) { echo "810: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, new S, 512); echo "811: no error\n"; } catch (Throwable $t) { echo "811: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, INF); echo "812: no error\n"; } catch (Throwable $t) { echo "812: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, NAN); echo "813: no error\n"; } catch (Throwable $t) { echo "813: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, 1e20); echo "814: no error\n"; } catch (Throwable $t) { echo "814: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, ""); echo "815: no error\n"; } catch (Throwable $t) { echo "815: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, "abc"); echo "816: no error\n"; } catch (Throwable $t) { echo "816: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, "5abc"); echo "817: no error\n"; } catch (Throwable $t) { echo "817: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, []); echo "818: no error\n"; } catch (Throwable $t) { echo "818: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, [1]); echo "819: no error\n"; } catch (Throwable $t) { echo "819: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, new stdClass); echo "820: no error\n"; } catch (Throwable $t) { echo "820: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, new S); echo "821: no error\n"; } catch (Throwable $t) { echo "821: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, 512, 1); echo "822: no error\n"; } catch (Throwable $t) { echo "822: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_last_error(1); echo "823: no error\n"; } catch (Throwable $t) { echo "823: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_last_error_msg(1); echo "824: no error\n"; } catch (Throwable $t) { echo "824: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(null); echo "825: no error\n"; } catch (Throwable $t) { echo "825: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(false); echo "826: no error\n"; } catch (Throwable $t) { echo "826: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(true); echo "827: no error\n"; } catch (Throwable $t) { echo "827: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(0); echo "828: no error\n"; } catch (Throwable $t) { echo "828: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(-1); echo "829: no error\n"; } catch (Throwable $t) { echo "829: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(1.5); echo "830: no error\n"; } catch (Throwable $t) { echo "830: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(INF); echo "831: no error\n"; } catch (Throwable $t) { echo "831: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(NAN); echo "832: no error\n"; } catch (Throwable $t) { echo "832: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(1e20); echo "833: no error\n"; } catch (Throwable $t) { echo "833: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(""); echo "834: no error\n"; } catch (Throwable $t) { echo "834: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("abc"); echo "835: no error\n"; } catch (Throwable $t) { echo "835: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("5"); echo "836: no error\n"; } catch (Throwable $t) { echo "836: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("5abc"); echo "837: no error\n"; } catch (Throwable $t) { echo "837: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(" 5"); echo "838: no error\n"; } catch (Throwable $t) { echo "838: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("5 "); echo "839: no error\n"; } catch (Throwable $t) { echo "839: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("1.5"); echo "840: no error\n"; } catch (Throwable $t) { echo "840: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key(); echo "841: no error\n"; } catch (Throwable $t) { echo "841: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key([1], 1); echo "842: no error\n"; } catch (Throwable $t) { echo "842: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = krsort($v0, 0); echo "843: no error\n"; } catch (Throwable $t) { echo "843: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = krsort($v0, 0); echo "844: no error\n"; } catch (Throwable $t) { echo "844: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = krsort($v0, 0); echo "845: no error\n"; } catch (Throwable $t) { echo "845: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = krsort($v0, 0); echo "846: no error\n"; } catch (Throwable $t) { echo "846: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = krsort($v0, 0); echo "847: no error\n"; } catch (Throwable $t) { echo "847: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = krsort($v0, 0); echo "848: no error\n"; } catch (Throwable $t) { echo "848: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = krsort($v0, 0); echo "849: no error\n"; } catch (Throwable $t) { echo "849: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = krsort($v0, 0); echo "850: no error\n"; } catch (Throwable $t) { echo "850: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = krsort($v0, 0); echo "851: no error\n"; } catch (Throwable $t) { echo "851: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = krsort($v0, 0); echo "852: no error\n"; } catch (Throwable $t) { echo "852: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = krsort($v0, 0); echo "853: no error\n"; } catch (Throwable $t) { echo "853: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = krsort($v0, 0); echo "854: no error\n"; } catch (Throwable $t) { echo "854: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = krsort($v0, 0); echo "855: no error\n"; } catch (Throwable $t) { echo "855: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = krsort($v0, 0); echo "856: no error\n"; } catch (Throwable $t) { echo "856: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = krsort($v0, 0); echo "857: no error\n"; } catch (Throwable $t) { echo "857: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = krsort($v0, 0); echo "858: no error\n"; } catch (Throwable $t) { echo "858: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = krsort($v0, 0); echo "859: no error\n"; } catch (Throwable $t) { echo "859: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = krsort($v0, 0); echo "860: no error\n"; } catch (Throwable $t) { echo "860: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, INF); echo "861: no error\n"; } catch (Throwable $t) { echo "861: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, NAN); echo "862: no error\n"; } catch (Throwable $t) { echo "862: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, 1e20); echo "863: no error\n"; } catch (Throwable $t) { echo "863: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, ""); echo "864: no error\n"; } catch (Throwable $t) { echo "864: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, "abc"); echo "865: no error\n"; } catch (Throwable $t) { echo "865: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, "5abc"); echo "866: no error\n"; } catch (Throwable $t) { echo "866: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, []); echo "867: no error\n"; } catch (Throwable $t) { echo "867: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, [1]); echo "868: no error\n"; } catch (Throwable $t) { echo "868: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, new stdClass); echo "869: no error\n"; } catch (Throwable $t) { echo "869: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, new S); echo "870: no error\n"; } catch (Throwable $t) { echo "870: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, 0, 1); echo "871: no error\n"; } catch (Throwable $t) { echo "871: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = ksort($v0, 0); echo "872: no error\n"; } catch (Throwable $t) { echo "872: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = ksort($v0, 0); echo "873: no error\n"; } catch (Throwable $t) { echo "873: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = ksort($v0, 0); echo "874: no error\n"; } catch (Throwable $t) { echo "874: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = ksort($v0, 0); echo "875: no error\n"; } catch (Throwable $t) { echo "875: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = ksort($v0, 0); echo "876: no error\n"; } catch (Throwable $t) { echo "876: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = ksort($v0, 0); echo "877: no error\n"; } catch (Throwable $t) { echo "877: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = ksort($v0, 0); echo "878: no error\n"; } catch (Throwable $t) { echo "878: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = ksort($v0, 0); echo "879: no error\n"; } catch (Throwable $t) { echo "879: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = ksort($v0, 0); echo "880: no error\n"; } catch (Throwable $t) { echo "880: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = ksort($v0, 0); echo "881: no error\n"; } catch (Throwable $t) { echo "881: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = ksort($v0, 0); echo "882: no error\n"; } catch (Throwable $t) { echo "882: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = ksort($v0, 0); echo "883: no error\n"; } catch (Throwable $t) { echo "883: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = ksort($v0, 0); echo "884: no error\n"; } catch (Throwable $t) { echo "884: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = ksort($v0, 0); echo "885: no error\n"; } catch (Throwable $t) { echo "885: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = ksort($v0, 0); echo "886: no error\n"; } catch (Throwable $t) { echo "886: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = ksort($v0, 0); echo "887: no error\n"; } catch (Throwable $t) { echo "887: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = ksort($v0, 0); echo "888: no error\n"; } catch (Throwable $t) { echo "888: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = ksort($v0, 0); echo "889: no error\n"; } catch (Throwable $t) { echo "889: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, INF); echo "890: no error\n"; } catch (Throwable $t) { echo "890: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, NAN); echo "891: no error\n"; } catch (Throwable $t) { echo "891: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, 1e20); echo "892: no error\n"; } catch (Throwable $t) { echo "892: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, ""); echo "893: no error\n"; } catch (Throwable $t) { echo "893: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, "abc"); echo "894: no error\n"; } catch (Throwable $t) { echo "894: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, "5abc"); echo "895: no error\n"; } catch (Throwable $t) { echo "895: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, []); echo "896: no error\n"; } catch (Throwable $t) { echo "896: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, [1]); echo "897: no error\n"; } catch (Throwable $t) { echo "897: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, new stdClass); echo "898: no error\n"; } catch (Throwable $t) { echo "898: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, new S); echo "899: no error\n"; } catch (Throwable $t) { echo "899: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, 0, 1); echo "900: no error\n"; } catch (Throwable $t) { echo "900: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = lcfirst([]); echo "901: no error\n"; } catch (Throwable $t) { echo "901: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = lcfirst([1]); echo "902: no error\n"; } catch (Throwable $t) { echo "902: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = lcfirst(new stdClass); echo "903: no error\n"; } catch (Throwable $t) { echo "903: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = lcfirst(); echo "904: no error\n"; } catch (Throwable $t) { echo "904: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = lcfirst("a", 1); echo "905: no error\n"; } catch (Throwable $t) { echo "905: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim([], " "); echo "906: no error\n"; } catch (Throwable $t) { echo "906: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim([1], " "); echo "907: no error\n"; } catch (Throwable $t) { echo "907: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim(new stdClass, " "); echo "908: no error\n"; } catch (Throwable $t) { echo "908: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim("a", []); echo "909: no error\n"; } catch (Throwable $t) { echo "909: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim("a", [1]); echo "910: no error\n"; } catch (Throwable $t) { echo "910: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim("a", new stdClass); echo "911: no error\n"; } catch (Throwable $t) { echo "911: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim("a", " ", 1); echo "912: no error\n"; } catch (Throwable $t) { echo "912: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max(1); echo "913: no error\n"; } catch (Throwable $t) { echo "913: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(null, "m"); echo "914: no error\n"; } catch (Throwable $t) { echo "914: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(false, "m"); echo "915: no error\n"; } catch (Throwable $t) { echo "915: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(true, "m"); echo "916: no error\n"; } catch (Throwable $t) { echo "916: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(0, "m"); echo "917: no error\n"; } catch (Throwable $t) { echo "917: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(-1, "m"); echo "918: no error\n"; } catch (Throwable $t) { echo "918: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(1.5, "m"); echo "919: no error\n"; } catch (Throwable $t) { echo "919: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(INF, "m"); echo "920: no error\n"; } catch (Throwable $t) { echo "920: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(NAN, "m"); echo "921: no error\n"; } catch (Throwable $t) { echo "921: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists(1e20, "m"); echo "922: no error\n"; } catch (Throwable $t) { echo "922: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists([], "m"); echo "923: no error\n"; } catch (Throwable $t) { echo "923: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists([1], "m"); echo "924: no error\n"; } catch (Throwable $t) { echo "924: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists("stdClass", []); echo "925: no error\n"; } catch (Throwable $t) { echo "925: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists("stdClass", [1]); echo "926: no error\n"; } catch (Throwable $t) { echo "926: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists("stdClass", new stdClass); echo "927: no error\n"; } catch (Throwable $t) { echo "927: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists("stdClass"); echo "928: no error\n"; } catch (Throwable $t) { echo "928: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = method_exists("stdClass", "m", 1); echo "929: no error\n"; } catch (Throwable $t) { echo "929: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min(1); echo "930: no error\n"; } catch (Throwable $t) { echo "930: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = next($v0); echo "931: no error\n"; } catch (Throwable $t) { echo "931: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = next($v0); echo "932: no error\n"; } catch (Throwable $t) { echo "932: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = next($v0); echo "933: no error\n"; } catch (Throwable $t) { echo "933: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = next($v0); echo "934: no error\n"; } catch (Throwable $t) { echo "934: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = next($v0); echo "935: no error\n"; } catch (Throwable $t) { echo "935: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = next($v0); echo "936: no error\n"; } catch (Throwable $t) { echo "936: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = next($v0); echo "937: no error\n"; } catch (Throwable $t) { echo "937: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = next($v0); echo "938: no error\n"; } catch (Throwable $t) { echo "938: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = next($v0); echo "939: no error\n"; } catch (Throwable $t) { echo "939: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = next($v0); echo "940: no error\n"; } catch (Throwable $t) { echo "940: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = next($v0); echo "941: no error\n"; } catch (Throwable $t) { echo "941: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = next($v0); echo "942: no error\n"; } catch (Throwable $t) { echo "942: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = next($v0); echo "943: no error\n"; } catch (Throwable $t) { echo "943: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = next($v0); echo "944: no error\n"; } catch (Throwable $t) { echo "944: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = next($v0); echo "945: no error\n"; } catch (Throwable $t) { echo "945: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = next($v0); echo "946: no error\n"; } catch (Throwable $t) { echo "946: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = next(); echo "947: no error\n"; } catch (Throwable $t) { echo "947: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = next($v0, 1); echo "948: no error\n"; } catch (Throwable $t) { echo "948: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("", 1, ".", ","); echo "949: no error\n"; } catch (Throwable $t) { echo "949: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("abc", 1, ".", ","); echo "950: no error\n"; } catch (Throwable $t) { echo "950: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("5abc", 1, ".", ","); echo "951: no error\n"; } catch (Throwable $t) { echo "951: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format([], 1, ".", ","); echo "952: no error\n"; } catch (Throwable $t) { echo "952: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format([1], 1, ".", ","); echo "953: no error\n"; } catch (Throwable $t) { echo "953: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(new stdClass, 1, ".", ","); echo "954: no error\n"; } catch (Throwable $t) { echo "954: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(new S, 1, ".", ","); echo "955: no error\n"; } catch (Throwable $t) { echo "955: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, INF, ".", ","); echo "956: no error\n"; } catch (Throwable $t) { echo "956: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, NAN, ".", ","); echo "957: no error\n"; } catch (Throwable $t) { echo "957: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1e20, ".", ","); echo "958: no error\n"; } catch (Throwable $t) { echo "958: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "", ".", ","); echo "959: no error\n"; } catch (Throwable $t) { echo "959: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "abc", ".", ","); echo "960: no error\n"; } catch (Throwable $t) { echo "960: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "5abc", ".", ","); echo "961: no error\n"; } catch (Throwable $t) { echo "961: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, [], ".", ","); echo "962: no error\n"; } catch (Throwable $t) { echo "962: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, [1], ".", ","); echo "963: no error\n"; } catch (Throwable $t) { echo "963: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, new stdClass, ".", ","); echo "964: no error\n"; } catch (Throwable $t) { echo "964: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, new S, ".", ","); echo "965: no error\n"; } catch (Throwable $t) { echo "965: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, [], ","); echo "966: no error\n"; } catch (Throwable $t) { echo "966: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, [1], ","); echo "967: no error\n"; } catch (Throwable $t) { echo "967: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, new stdClass, ","); echo "968: no error\n"; } catch (Throwable $t) { echo "968: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, ".", []); echo "969: no error\n"; } catch (Throwable $t) { echo "969: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, ".", [1]); echo "970: no error\n"; } catch (Throwable $t) { echo "970: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, ".", new stdClass); echo "971: no error\n"; } catch (Throwable $t) { echo "971: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, ".", ",", 1); echo "972: no error\n"; } catch (Throwable $t) { echo "972: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ord([]); echo "973: no error\n"; } catch (Throwable $t) { echo "973: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ord([1]); echo "974: no error\n"; } catch (Throwable $t) { echo "974: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ord(new stdClass); echo "975: no error\n"; } catch (Throwable $t) { echo "975: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ord(); echo "976: no error\n"; } catch (Throwable $t) { echo "976: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ord("a", 1); echo "977: no error\n"; } catch (Throwable $t) { echo "977: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pi(1); echo "978: no error\n"; } catch (Throwable $t) { echo "978: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(null); echo "979: no error\n"; } catch (Throwable $t) { echo "979: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(false); echo "980: no error\n"; } catch (Throwable $t) { echo "980: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(true); echo "981: no error\n"; } catch (Throwable $t) { echo "981: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(0); echo "982: no error\n"; } catch (Throwable $t) { echo "982: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(-1); echo "983: no error\n"; } catch (Throwable $t) { echo "983: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(1.5); echo "984: no error\n"; } catch (Throwable $t) { echo "984: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(INF); echo "985: no error\n"; } catch (Throwable $t) { echo "985: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(NAN); echo "986: no error\n"; } catch (Throwable $t) { echo "986: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(1e20); echo "987: no error\n"; } catch (Throwable $t) { echo "987: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(""); echo "988: no error\n"; } catch (Throwable $t) { echo "988: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("abc"); echo "989: no error\n"; } catch (Throwable $t) { echo "989: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("5"); echo "990: no error\n"; } catch (Throwable $t) { echo "990: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("5abc"); echo "991: no error\n"; } catch (Throwable $t) { echo "991: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(" 5"); echo "992: no error\n"; } catch (Throwable $t) { echo "992: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("5 "); echo "993: no error\n"; } catch (Throwable $t) { echo "993: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("1.5"); echo "994: no error\n"; } catch (Throwable $t) { echo "994: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos(); echo "995: no error\n"; } catch (Throwable $t) { echo "995: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos([1], 1); echo "996: no error\n"; } catch (Throwable $t) { echo "996: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = prev($v0); echo "997: no error\n"; } catch (Throwable $t) { echo "997: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = prev($v0); echo "998: no error\n"; } catch (Throwable $t) { echo "998: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = prev($v0); echo "999: no error\n"; } catch (Throwable $t) { echo "999: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = prev($v0); echo "1000: no error\n"; } catch (Throwable $t) { echo "1000: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = prev($v0); echo "1001: no error\n"; } catch (Throwable $t) { echo "1001: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = prev($v0); echo "1002: no error\n"; } catch (Throwable $t) { echo "1002: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = prev($v0); echo "1003: no error\n"; } catch (Throwable $t) { echo "1003: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = prev($v0); echo "1004: no error\n"; } catch (Throwable $t) { echo "1004: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = prev($v0); echo "1005: no error\n"; } catch (Throwable $t) { echo "1005: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = prev($v0); echo "1006: no error\n"; } catch (Throwable $t) { echo "1006: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = prev($v0); echo "1007: no error\n"; } catch (Throwable $t) { echo "1007: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = prev($v0); echo "1008: no error\n"; } catch (Throwable $t) { echo "1008: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = prev($v0); echo "1009: no error\n"; } catch (Throwable $t) { echo "1009: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = prev($v0); echo "1010: no error\n"; } catch (Throwable $t) { echo "1010: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = prev($v0); echo "1011: no error\n"; } catch (Throwable $t) { echo "1011: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = prev($v0); echo "1012: no error\n"; } catch (Throwable $t) { echo "1012: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = prev(); echo "1013: no error\n"; } catch (Throwable $t) { echo "1013: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = prev($v0, 1); echo "1014: no error\n"; } catch (Throwable $t) { echo "1014: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf([], 1); echo "1015: no error\n"; } catch (Throwable $t) { echo "1015: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf([1], 1); echo "1016: no error\n"; } catch (Throwable $t) { echo "1016: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf(new stdClass, 1); echo "1017: no error\n"; } catch (Throwable $t) { echo "1017: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf("%s"); echo "1019: no error\n"; } catch (Throwable $t) { echo "1019: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = print_r(1, []); echo "1020: no error\n"; } catch (Throwable $t) { echo "1020: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = print_r(1, [1]); echo "1021: no error\n"; } catch (Throwable $t) { echo "1021: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = print_r(1, new stdClass); echo "1022: no error\n"; } catch (Throwable $t) { echo "1022: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = print_r(1, new S); echo "1023: no error\n"; } catch (Throwable $t) { echo "1023: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = print_r(1, true, 1); echo "1024: no error\n"; } catch (Throwable $t) { echo "1024: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(null, "p"); echo "1025: no error\n"; } catch (Throwable $t) { echo "1025: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(false, "p"); echo "1026: no error\n"; } catch (Throwable $t) { echo "1026: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(true, "p"); echo "1027: no error\n"; } catch (Throwable $t) { echo "1027: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(0, "p"); echo "1028: no error\n"; } catch (Throwable $t) { echo "1028: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(-1, "p"); echo "1029: no error\n"; } catch (Throwable $t) { echo "1029: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(1.5, "p"); echo "1030: no error\n"; } catch (Throwable $t) { echo "1030: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(INF, "p"); echo "1031: no error\n"; } catch (Throwable $t) { echo "1031: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(NAN, "p"); echo "1032: no error\n"; } catch (Throwable $t) { echo "1032: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists(1e20, "p"); echo "1033: no error\n"; } catch (Throwable $t) { echo "1033: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists([], "p"); echo "1034: no error\n"; } catch (Throwable $t) { echo "1034: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists([1], "p"); echo "1035: no error\n"; } catch (Throwable $t) { echo "1035: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists("stdClass", []); echo "1036: no error\n"; } catch (Throwable $t) { echo "1036: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists("stdClass", [1]); echo "1037: no error\n"; } catch (Throwable $t) { echo "1037: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists("stdClass", new stdClass); echo "1038: no error\n"; } catch (Throwable $t) { echo "1038: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists("stdClass"); echo "1039: no error\n"; } catch (Throwable $t) { echo "1039: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = property_exists("stdClass", "p", 1); echo "1040: no error\n"; } catch (Throwable $t) { echo "1040: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = reset($v0); echo "1041: no error\n"; } catch (Throwable $t) { echo "1041: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = reset($v0); echo "1042: no error\n"; } catch (Throwable $t) { echo "1042: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = reset($v0); echo "1043: no error\n"; } catch (Throwable $t) { echo "1043: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = reset($v0); echo "1044: no error\n"; } catch (Throwable $t) { echo "1044: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = reset($v0); echo "1045: no error\n"; } catch (Throwable $t) { echo "1045: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = reset($v0); echo "1046: no error\n"; } catch (Throwable $t) { echo "1046: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = reset($v0); echo "1047: no error\n"; } catch (Throwable $t) { echo "1047: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = reset($v0); echo "1048: no error\n"; } catch (Throwable $t) { echo "1048: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = reset($v0); echo "1049: no error\n"; } catch (Throwable $t) { echo "1049: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = reset($v0); echo "1050: no error\n"; } catch (Throwable $t) { echo "1050: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = reset($v0); echo "1051: no error\n"; } catch (Throwable $t) { echo "1051: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = reset($v0); echo "1052: no error\n"; } catch (Throwable $t) { echo "1052: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = reset($v0); echo "1053: no error\n"; } catch (Throwable $t) { echo "1053: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = reset($v0); echo "1054: no error\n"; } catch (Throwable $t) { echo "1054: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = reset($v0); echo "1055: no error\n"; } catch (Throwable $t) { echo "1055: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = reset($v0); echo "1056: no error\n"; } catch (Throwable $t) { echo "1056: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = reset(); echo "1057: no error\n"; } catch (Throwable $t) { echo "1057: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = reset($v0, 1); echo "1058: no error\n"; } catch (Throwable $t) { echo "1058: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("", 0, 1); echo "1059: no error\n"; } catch (Throwable $t) { echo "1059: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("abc", 0, 1); echo "1060: no error\n"; } catch (Throwable $t) { echo "1060: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("5abc", 0, 1); echo "1061: no error\n"; } catch (Throwable $t) { echo "1061: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round([], 0, 1); echo "1062: no error\n"; } catch (Throwable $t) { echo "1062: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round([1], 0, 1); echo "1063: no error\n"; } catch (Throwable $t) { echo "1063: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(new stdClass, 0, 1); echo "1064: no error\n"; } catch (Throwable $t) { echo "1064: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(new S, 0, 1); echo "1065: no error\n"; } catch (Throwable $t) { echo "1065: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, INF, 1); echo "1066: no error\n"; } catch (Throwable $t) { echo "1066: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, NAN, 1); echo "1067: no error\n"; } catch (Throwable $t) { echo "1067: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 1e20, 1); echo "1068: no error\n"; } catch (Throwable $t) { echo "1068: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "", 1); echo "1069: no error\n"; } catch (Throwable $t) { echo "1069: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "abc", 1); echo "1070: no error\n"; } catch (Throwable $t) { echo "1070: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "5abc", 1); echo "1071: no error\n"; } catch (Throwable $t) { echo "1071: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, [], 1); echo "1072: no error\n"; } catch (Throwable $t) { echo "1072: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, [1], 1); echo "1073: no error\n"; } catch (Throwable $t) { echo "1073: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, new stdClass, 1); echo "1074: no error\n"; } catch (Throwable $t) { echo "1074: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, new S, 1); echo "1075: no error\n"; } catch (Throwable $t) { echo "1075: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, 0); echo "1077: no error\n"; } catch (Throwable $t) { echo "1077: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, -1); echo "1078: no error\n"; } catch (Throwable $t) { echo "1078: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, INF); echo "1079: no error\n"; } catch (Throwable $t) { echo "1079: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, NAN); echo "1080: no error\n"; } catch (Throwable $t) { echo "1080: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, 1e20); echo "1081: no error\n"; } catch (Throwable $t) { echo "1081: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, ""); echo "1082: no error\n"; } catch (Throwable $t) { echo "1082: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, "abc"); echo "1083: no error\n"; } catch (Throwable $t) { echo "1083: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, "5abc"); echo "1084: no error\n"; } catch (Throwable $t) { echo "1084: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, []); echo "1085: no error\n"; } catch (Throwable $t) { echo "1085: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, [1]); echo "1086: no error\n"; } catch (Throwable $t) { echo "1086: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, new stdClass); echo "1087: no error\n"; } catch (Throwable $t) { echo "1087: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, new S); echo "1088: no error\n"; } catch (Throwable $t) { echo "1088: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, 1, 1); echo "1089: no error\n"; } catch (Throwable $t) { echo "1089: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = rsort($v0, 0); echo "1090: no error\n"; } catch (Throwable $t) { echo "1090: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = rsort($v0, 0); echo "1091: no error\n"; } catch (Throwable $t) { echo "1091: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = rsort($v0, 0); echo "1092: no error\n"; } catch (Throwable $t) { echo "1092: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = rsort($v0, 0); echo "1093: no error\n"; } catch (Throwable $t) { echo "1093: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = rsort($v0, 0); echo "1094: no error\n"; } catch (Throwable $t) { echo "1094: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = rsort($v0, 0); echo "1095: no error\n"; } catch (Throwable $t) { echo "1095: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = rsort($v0, 0); echo "1096: no error\n"; } catch (Throwable $t) { echo "1096: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = rsort($v0, 0); echo "1097: no error\n"; } catch (Throwable $t) { echo "1097: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = rsort($v0, 0); echo "1098: no error\n"; } catch (Throwable $t) { echo "1098: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = rsort($v0, 0); echo "1099: no error\n"; } catch (Throwable $t) { echo "1099: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = rsort($v0, 0); echo "1100: no error\n"; } catch (Throwable $t) { echo "1100: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = rsort($v0, 0); echo "1101: no error\n"; } catch (Throwable $t) { echo "1101: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = rsort($v0, 0); echo "1102: no error\n"; } catch (Throwable $t) { echo "1102: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = rsort($v0, 0); echo "1103: no error\n"; } catch (Throwable $t) { echo "1103: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = rsort($v0, 0); echo "1104: no error\n"; } catch (Throwable $t) { echo "1104: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = rsort($v0, 0); echo "1105: no error\n"; } catch (Throwable $t) { echo "1105: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = rsort($v0, 0); echo "1106: no error\n"; } catch (Throwable $t) { echo "1106: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = rsort($v0, 0); echo "1107: no error\n"; } catch (Throwable $t) { echo "1107: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, INF); echo "1108: no error\n"; } catch (Throwable $t) { echo "1108: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, NAN); echo "1109: no error\n"; } catch (Throwable $t) { echo "1109: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, 1e20); echo "1110: no error\n"; } catch (Throwable $t) { echo "1110: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, ""); echo "1111: no error\n"; } catch (Throwable $t) { echo "1111: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, "abc"); echo "1112: no error\n"; } catch (Throwable $t) { echo "1112: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, "5abc"); echo "1113: no error\n"; } catch (Throwable $t) { echo "1113: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, []); echo "1114: no error\n"; } catch (Throwable $t) { echo "1114: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, [1]); echo "1115: no error\n"; } catch (Throwable $t) { echo "1115: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, new stdClass); echo "1116: no error\n"; } catch (Throwable $t) { echo "1116: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, new S); echo "1117: no error\n"; } catch (Throwable $t) { echo "1117: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, 0, 1); echo "1118: no error\n"; } catch (Throwable $t) { echo "1118: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim([], " "); echo "1119: no error\n"; } catch (Throwable $t) { echo "1119: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim([1], " "); echo "1120: no error\n"; } catch (Throwable $t) { echo "1120: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim(new stdClass, " "); echo "1121: no error\n"; } catch (Throwable $t) { echo "1121: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim("a", []); echo "1122: no error\n"; } catch (Throwable $t) { echo "1122: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim("a", [1]); echo "1123: no error\n"; } catch (Throwable $t) { echo "1123: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim("a", new stdClass); echo "1124: no error\n"; } catch (Throwable $t) { echo "1124: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim("a", " ", 1); echo "1125: no error\n"; } catch (Throwable $t) { echo "1125: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, false); echo "1126: no error\n"; } catch (Throwable $t) { echo "1126: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, true); echo "1127: no error\n"; } catch (Throwable $t) { echo "1127: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, 0); echo "1128: no error\n"; } catch (Throwable $t) { echo "1128: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, -1); echo "1129: no error\n"; } catch (Throwable $t) { echo "1129: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, 1.5); echo "1130: no error\n"; } catch (Throwable $t) { echo "1130: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, INF); echo "1131: no error\n"; } catch (Throwable $t) { echo "1131: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, 1e20); echo "1132: no error\n"; } catch (Throwable $t) { echo "1132: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, ""); echo "1133: no error\n"; } catch (Throwable $t) { echo "1133: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "abc"); echo "1134: no error\n"; } catch (Throwable $t) { echo "1134: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "5"); echo "1135: no error\n"; } catch (Throwable $t) { echo "1135: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "5abc"); echo "1136: no error\n"; } catch (Throwable $t) { echo "1136: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, " 5"); echo "1137: no error\n"; } catch (Throwable $t) { echo "1137: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "5 "); echo "1138: no error\n"; } catch (Throwable $t) { echo "1138: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "1.5"); echo "1139: no error\n"; } catch (Throwable $t) { echo "1139: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, []); echo "1140: no error\n"; } catch (Throwable $t) { echo "1140: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, [1]); echo "1141: no error\n"; } catch (Throwable $t) { echo "1141: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, new stdClass); echo "1142: no error\n"; } catch (Throwable $t) { echo "1142: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0); echo "1144: no error\n"; } catch (Throwable $t) { echo "1144: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "int", 1); echo "1145: no error\n"; } catch (Throwable $t) { echo "1145: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = sort($v0, 0); echo "1146: no error\n"; } catch (Throwable $t) { echo "1146: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = false; $r = sort($v0, 0); echo "1147: no error\n"; } catch (Throwable $t) { echo "1147: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = true; $r = sort($v0, 0); echo "1148: no error\n"; } catch (Throwable $t) { echo "1148: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 0; $r = sort($v0, 0); echo "1149: no error\n"; } catch (Throwable $t) { echo "1149: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = sort($v0, 0); echo "1150: no error\n"; } catch (Throwable $t) { echo "1150: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1.5; $r = sort($v0, 0); echo "1151: no error\n"; } catch (Throwable $t) { echo "1151: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = INF; $r = sort($v0, 0); echo "1152: no error\n"; } catch (Throwable $t) { echo "1152: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = NAN; $r = sort($v0, 0); echo "1153: no error\n"; } catch (Throwable $t) { echo "1153: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = sort($v0, 0); echo "1154: no error\n"; } catch (Throwable $t) { echo "1154: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = ""; $r = sort($v0, 0); echo "1155: no error\n"; } catch (Throwable $t) { echo "1155: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = sort($v0, 0); echo "1156: no error\n"; } catch (Throwable $t) { echo "1156: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5"; $r = sort($v0, 0); echo "1157: no error\n"; } catch (Throwable $t) { echo "1157: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5abc"; $r = sort($v0, 0); echo "1158: no error\n"; } catch (Throwable $t) { echo "1158: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = " 5"; $r = sort($v0, 0); echo "1159: no error\n"; } catch (Throwable $t) { echo "1159: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "5 "; $r = sort($v0, 0); echo "1160: no error\n"; } catch (Throwable $t) { echo "1160: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "1.5"; $r = sort($v0, 0); echo "1161: no error\n"; } catch (Throwable $t) { echo "1161: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = sort($v0, 0); echo "1162: no error\n"; } catch (Throwable $t) { echo "1162: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new S; $r = sort($v0, 0); echo "1163: no error\n"; } catch (Throwable $t) { echo "1163: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, INF); echo "1164: no error\n"; } catch (Throwable $t) { echo "1164: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, NAN); echo "1165: no error\n"; } catch (Throwable $t) { echo "1165: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, 1e20); echo "1166: no error\n"; } catch (Throwable $t) { echo "1166: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, ""); echo "1167: no error\n"; } catch (Throwable $t) { echo "1167: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, "abc"); echo "1168: no error\n"; } catch (Throwable $t) { echo "1168: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, "5abc"); echo "1169: no error\n"; } catch (Throwable $t) { echo "1169: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, []); echo "1170: no error\n"; } catch (Throwable $t) { echo "1170: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, [1]); echo "1171: no error\n"; } catch (Throwable $t) { echo "1171: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, new stdClass); echo "1172: no error\n"; } catch (Throwable $t) { echo "1172: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, new S); echo "1173: no error\n"; } catch (Throwable $t) { echo "1173: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, 0, 1); echo "1174: no error\n"; } catch (Throwable $t) { echo "1174: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(null); echo "1175: no error\n"; } catch (Throwable $t) { echo "1175: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(false); echo "1176: no error\n"; } catch (Throwable $t) { echo "1176: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(true); echo "1177: no error\n"; } catch (Throwable $t) { echo "1177: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(0); echo "1178: no error\n"; } catch (Throwable $t) { echo "1178: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(-1); echo "1179: no error\n"; } catch (Throwable $t) { echo "1179: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(1.5); echo "1180: no error\n"; } catch (Throwable $t) { echo "1180: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(INF); echo "1181: no error\n"; } catch (Throwable $t) { echo "1181: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(NAN); echo "1182: no error\n"; } catch (Throwable $t) { echo "1182: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(1e20); echo "1183: no error\n"; } catch (Throwable $t) { echo "1183: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(""); echo "1184: no error\n"; } catch (Throwable $t) { echo "1184: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("abc"); echo "1185: no error\n"; } catch (Throwable $t) { echo "1185: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("5"); echo "1186: no error\n"; } catch (Throwable $t) { echo "1186: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("5abc"); echo "1187: no error\n"; } catch (Throwable $t) { echo "1187: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(" 5"); echo "1188: no error\n"; } catch (Throwable $t) { echo "1188: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("5 "); echo "1189: no error\n"; } catch (Throwable $t) { echo "1189: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("1.5"); echo "1190: no error\n"; } catch (Throwable $t) { echo "1190: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash([]); echo "1191: no error\n"; } catch (Throwable $t) { echo "1191: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash([1]); echo "1192: no error\n"; } catch (Throwable $t) { echo "1192: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(); echo "1193: no error\n"; } catch (Throwable $t) { echo "1193: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash(new stdClass, 1); echo "1194: no error\n"; } catch (Throwable $t) { echo "1194: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(null); echo "1195: no error\n"; } catch (Throwable $t) { echo "1195: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(false); echo "1196: no error\n"; } catch (Throwable $t) { echo "1196: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(true); echo "1197: no error\n"; } catch (Throwable $t) { echo "1197: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(0); echo "1198: no error\n"; } catch (Throwable $t) { echo "1198: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(-1); echo "1199: no error\n"; } catch (Throwable $t) { echo "1199: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(1.5); echo "1200: no error\n"; } catch (Throwable $t) { echo "1200: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(INF); echo "1201: no error\n"; } catch (Throwable $t) { echo "1201: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(NAN); echo "1202: no error\n"; } catch (Throwable $t) { echo "1202: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(1e20); echo "1203: no error\n"; } catch (Throwable $t) { echo "1203: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(""); echo "1204: no error\n"; } catch (Throwable $t) { echo "1204: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("abc"); echo "1205: no error\n"; } catch (Throwable $t) { echo "1205: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("5"); echo "1206: no error\n"; } catch (Throwable $t) { echo "1206: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("5abc"); echo "1207: no error\n"; } catch (Throwable $t) { echo "1207: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(" 5"); echo "1208: no error\n"; } catch (Throwable $t) { echo "1208: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("5 "); echo "1209: no error\n"; } catch (Throwable $t) { echo "1209: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("1.5"); echo "1210: no error\n"; } catch (Throwable $t) { echo "1210: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id([]); echo "1211: no error\n"; } catch (Throwable $t) { echo "1211: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id([1]); echo "1212: no error\n"; } catch (Throwable $t) { echo "1212: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(); echo "1213: no error\n"; } catch (Throwable $t) { echo "1213: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id(new stdClass, 1); echo "1214: no error\n"; } catch (Throwable $t) { echo "1214: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf([], 1); echo "1215: no error\n"; } catch (Throwable $t) { echo "1215: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf([1], 1); echo "1216: no error\n"; } catch (Throwable $t) { echo "1216: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf(new stdClass, 1); echo "1217: no error\n"; } catch (Throwable $t) { echo "1217: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf("%s"); echo "1219: no error\n"; } catch (Throwable $t) { echo "1219: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt(""); echo "1220: no error\n"; } catch (Throwable $t) { echo "1220: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt("abc"); echo "1221: no error\n"; } catch (Throwable $t) { echo "1221: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt("5abc"); echo "1222: no error\n"; } catch (Throwable $t) { echo "1222: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt([]); echo "1223: no error\n"; } catch (Throwable $t) { echo "1223: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt([1]); echo "1224: no error\n"; } catch (Throwable $t) { echo "1224: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt(new stdClass); echo "1225: no error\n"; } catch (Throwable $t) { echo "1225: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt(new S); echo "1226: no error\n"; } catch (Throwable $t) { echo "1226: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt(); echo "1227: no error\n"; } catch (Throwable $t) { echo "1227: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt(4, 1); echo "1228: no error\n"; } catch (Throwable $t) { echo "1228: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp([], "b"); echo "1229: no error\n"; } catch (Throwable $t) { echo "1229: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp([1], "b"); echo "1230: no error\n"; } catch (Throwable $t) { echo "1230: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp(new stdClass, "b"); echo "1231: no error\n"; } catch (Throwable $t) { echo "1231: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp("a", []); echo "1232: no error\n"; } catch (Throwable $t) { echo "1232: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp("a", [1]); echo "1233: no error\n"; } catch (Throwable $t) { echo "1233: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp("a", new stdClass); echo "1234: no error\n"; } catch (Throwable $t) { echo "1234: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp("a"); echo "1235: no error\n"; } catch (Throwable $t) { echo "1235: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strcmp("a", "b", 1); echo "1236: no error\n"; } catch (Throwable $t) { echo "1236: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains([], "a"); echo "1237: no error\n"; } catch (Throwable $t) { echo "1237: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains([1], "a"); echo "1238: no error\n"; } catch (Throwable $t) { echo "1238: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains(new stdClass, "a"); echo "1239: no error\n"; } catch (Throwable $t) { echo "1239: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains("ab", []); echo "1240: no error\n"; } catch (Throwable $t) { echo "1240: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains("ab", [1]); echo "1241: no error\n"; } catch (Throwable $t) { echo "1241: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains("ab", new stdClass); echo "1242: no error\n"; } catch (Throwable $t) { echo "1242: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains("ab"); echo "1243: no error\n"; } catch (Throwable $t) { echo "1243: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_contains("ab", "a", 1); echo "1244: no error\n"; } catch (Throwable $t) { echo "1244: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with([], "a"); echo "1245: no error\n"; } catch (Throwable $t) { echo "1245: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with([1], "a"); echo "1246: no error\n"; } catch (Throwable $t) { echo "1246: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with(new stdClass, "a"); echo "1247: no error\n"; } catch (Throwable $t) { echo "1247: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with("ab", []); echo "1248: no error\n"; } catch (Throwable $t) { echo "1248: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with("ab", [1]); echo "1249: no error\n"; } catch (Throwable $t) { echo "1249: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with("ab", new stdClass); echo "1250: no error\n"; } catch (Throwable $t) { echo "1250: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with("ab"); echo "1251: no error\n"; } catch (Throwable $t) { echo "1251: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_ends_with("ab", "a", 1); echo "1252: no error\n"; } catch (Throwable $t) { echo "1252: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strlen([]); echo "1253: no error\n"; } catch (Throwable $t) { echo "1253: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strlen([1]); echo "1254: no error\n"; } catch (Throwable $t) { echo "1254: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strlen(new stdClass); echo "1255: no error\n"; } catch (Throwable $t) { echo "1255: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strlen(); echo "1256: no error\n"; } catch (Throwable $t) { echo "1256: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strlen("a", 1); echo "1257: no error\n"; } catch (Throwable $t) { echo "1257: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad([], 3, "-", 0); echo "1258: no error\n"; } catch (Throwable $t) { echo "1258: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad([1], 3, "-", 0); echo "1259: no error\n"; } catch (Throwable $t) { echo "1259: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad(new stdClass, 3, "-", 0); echo "1260: no error\n"; } catch (Throwable $t) { echo "1260: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", INF, "-", 0); echo "1261: no error\n"; } catch (Throwable $t) { echo "1261: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", NAN, "-", 0); echo "1262: no error\n"; } catch (Throwable $t) { echo "1262: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 1e20, "-", 0); echo "1263: no error\n"; } catch (Throwable $t) { echo "1263: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "", "-", 0); echo "1264: no error\n"; } catch (Throwable $t) { echo "1264: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "abc", "-", 0); echo "1265: no error\n"; } catch (Throwable $t) { echo "1265: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "5abc", "-", 0); echo "1266: no error\n"; } catch (Throwable $t) { echo "1266: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", [], "-", 0); echo "1267: no error\n"; } catch (Throwable $t) { echo "1267: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", [1], "-", 0); echo "1268: no error\n"; } catch (Throwable $t) { echo "1268: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", new stdClass, "-", 0); echo "1269: no error\n"; } catch (Throwable $t) { echo "1269: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", new S, "-", 0); echo "1270: no error\n"; } catch (Throwable $t) { echo "1270: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, false, 0); echo "1271: no error\n"; } catch (Throwable $t) { echo "1271: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "", 0); echo "1272: no error\n"; } catch (Throwable $t) { echo "1272: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, [], 0); echo "1273: no error\n"; } catch (Throwable $t) { echo "1273: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, [1], 0); echo "1274: no error\n"; } catch (Throwable $t) { echo "1274: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, new stdClass, 0); echo "1275: no error\n"; } catch (Throwable $t) { echo "1275: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", -1); echo "1276: no error\n"; } catch (Throwable $t) { echo "1276: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", INF); echo "1277: no error\n"; } catch (Throwable $t) { echo "1277: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", NAN); echo "1278: no error\n"; } catch (Throwable $t) { echo "1278: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", 1e20); echo "1279: no error\n"; } catch (Throwable $t) { echo "1279: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", ""); echo "1280: no error\n"; } catch (Throwable $t) { echo "1280: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", "abc"); echo "1281: no error\n"; } catch (Throwable $t) { echo "1281: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", "5"); echo "1282: no error\n"; } catch (Throwable $t) { echo "1282: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", "5abc"); echo "1283: no error\n"; } catch (Throwable $t) { echo "1283: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", " 5"); echo "1284: no error\n"; } catch (Throwable $t) { echo "1284: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", "5 "); echo "1285: no error\n"; } catch (Throwable $t) { echo "1285: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", []); echo "1286: no error\n"; } catch (Throwable $t) { echo "1286: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", [1]); echo "1287: no error\n"; } catch (Throwable $t) { echo "1287: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", new stdClass); echo "1288: no error\n"; } catch (Throwable $t) { echo "1288: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", new S); echo "1289: no error\n"; } catch (Throwable $t) { echo "1289: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", 0, 1); echo "1290: no error\n"; } catch (Throwable $t) { echo "1290: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos([], "a", 0); echo "1291: no error\n"; } catch (Throwable $t) { echo "1291: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos([1], "a", 0); echo "1292: no error\n"; } catch (Throwable $t) { echo "1292: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos(new stdClass, "a", 0); echo "1293: no error\n"; } catch (Throwable $t) { echo "1293: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", [], 0); echo "1294: no error\n"; } catch (Throwable $t) { echo "1294: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", [1], 0); echo "1295: no error\n"; } catch (Throwable $t) { echo "1295: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", new stdClass, 0); echo "1296: no error\n"; } catch (Throwable $t) { echo "1296: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", INF); echo "1297: no error\n"; } catch (Throwable $t) { echo "1297: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", NAN); echo "1298: no error\n"; } catch (Throwable $t) { echo "1298: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", 1e20); echo "1299: no error\n"; } catch (Throwable $t) { echo "1299: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", ""); echo "1300: no error\n"; } catch (Throwable $t) { echo "1300: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", "abc"); echo "1301: no error\n"; } catch (Throwable $t) { echo "1301: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", "5"); echo "1302: no error\n"; } catch (Throwable $t) { echo "1302: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", "5abc"); echo "1303: no error\n"; } catch (Throwable $t) { echo "1303: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", " 5"); echo "1304: no error\n"; } catch (Throwable $t) { echo "1304: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", "5 "); echo "1305: no error\n"; } catch (Throwable $t) { echo "1305: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", []); echo "1306: no error\n"; } catch (Throwable $t) { echo "1306: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", [1]); echo "1307: no error\n"; } catch (Throwable $t) { echo "1307: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", new stdClass); echo "1308: no error\n"; } catch (Throwable $t) { echo "1308: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", new S); echo "1309: no error\n"; } catch (Throwable $t) { echo "1309: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", 0, 1); echo "1310: no error\n"; } catch (Throwable $t) { echo "1310: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat([], 2); echo "1311: no error\n"; } catch (Throwable $t) { echo "1311: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat([1], 2); echo "1312: no error\n"; } catch (Throwable $t) { echo "1312: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat(new stdClass, 2); echo "1313: no error\n"; } catch (Throwable $t) { echo "1313: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", -1); echo "1314: no error\n"; } catch (Throwable $t) { echo "1314: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", INF); echo "1315: no error\n"; } catch (Throwable $t) { echo "1315: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", NAN); echo "1316: no error\n"; } catch (Throwable $t) { echo "1316: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", 1e20); echo "1317: no error\n"; } catch (Throwable $t) { echo "1317: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", ""); echo "1318: no error\n"; } catch (Throwable $t) { echo "1318: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", "abc"); echo "1319: no error\n"; } catch (Throwable $t) { echo "1319: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", "5abc"); echo "1320: no error\n"; } catch (Throwable $t) { echo "1320: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", []); echo "1321: no error\n"; } catch (Throwable $t) { echo "1321: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", [1]); echo "1322: no error\n"; } catch (Throwable $t) { echo "1322: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", new stdClass); echo "1323: no error\n"; } catch (Throwable $t) { echo "1323: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", new S); echo "1324: no error\n"; } catch (Throwable $t) { echo "1324: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a"); echo "1325: no error\n"; } catch (Throwable $t) { echo "1325: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", 2, 1); echo "1326: no error\n"; } catch (Throwable $t) { echo "1326: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with([], "a"); echo "1327: no error\n"; } catch (Throwable $t) { echo "1327: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with([1], "a"); echo "1328: no error\n"; } catch (Throwable $t) { echo "1328: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with(new stdClass, "a"); echo "1329: no error\n"; } catch (Throwable $t) { echo "1329: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with("ab", []); echo "1330: no error\n"; } catch (Throwable $t) { echo "1330: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with("ab", [1]); echo "1331: no error\n"; } catch (Throwable $t) { echo "1331: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with("ab", new stdClass); echo "1332: no error\n"; } catch (Throwable $t) { echo "1332: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with("ab"); echo "1333: no error\n"; } catch (Throwable $t) { echo "1333: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_starts_with("ab", "a", 1); echo "1334: no error\n"; } catch (Throwable $t) { echo "1334: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtolower([]); echo "1335: no error\n"; } catch (Throwable $t) { echo "1335: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtolower([1]); echo "1336: no error\n"; } catch (Throwable $t) { echo "1336: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtolower(new stdClass); echo "1337: no error\n"; } catch (Throwable $t) { echo "1337: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtolower(); echo "1338: no error\n"; } catch (Throwable $t) { echo "1338: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtolower("a", 1); echo "1339: no error\n"; } catch (Throwable $t) { echo "1339: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtoupper([]); echo "1340: no error\n"; } catch (Throwable $t) { echo "1340: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtoupper([1]); echo "1341: no error\n"; } catch (Throwable $t) { echo "1341: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtoupper(new stdClass); echo "1342: no error\n"; } catch (Throwable $t) { echo "1342: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtoupper(); echo "1343: no error\n"; } catch (Throwable $t) { echo "1343: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strtoupper("a", 1); echo "1344: no error\n"; } catch (Throwable $t) { echo "1344: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strval(); echo "1346: no error\n"; } catch (Throwable $t) { echo "1346: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strval(1, 1); echo "1347: no error\n"; } catch (Throwable $t) { echo "1347: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr([], 1, 1); echo "1348: no error\n"; } catch (Throwable $t) { echo "1348: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr([1], 1, 1); echo "1349: no error\n"; } catch (Throwable $t) { echo "1349: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr(new stdClass, 1, 1); echo "1350: no error\n"; } catch (Throwable $t) { echo "1350: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", INF, 1); echo "1351: no error\n"; } catch (Throwable $t) { echo "1351: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", NAN, 1); echo "1352: no error\n"; } catch (Throwable $t) { echo "1352: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1e20, 1); echo "1353: no error\n"; } catch (Throwable $t) { echo "1353: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "", 1); echo "1354: no error\n"; } catch (Throwable $t) { echo "1354: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "abc", 1); echo "1355: no error\n"; } catch (Throwable $t) { echo "1355: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "5abc", 1); echo "1356: no error\n"; } catch (Throwable $t) { echo "1356: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", [], 1); echo "1357: no error\n"; } catch (Throwable $t) { echo "1357: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", [1], 1); echo "1358: no error\n"; } catch (Throwable $t) { echo "1358: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", new stdClass, 1); echo "1359: no error\n"; } catch (Throwable $t) { echo "1359: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", new S, 1); echo "1360: no error\n"; } catch (Throwable $t) { echo "1360: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, INF); echo "1361: no error\n"; } catch (Throwable $t) { echo "1361: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, NAN); echo "1362: no error\n"; } catch (Throwable $t) { echo "1362: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, 1e20); echo "1363: no error\n"; } catch (Throwable $t) { echo "1363: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, ""); echo "1364: no error\n"; } catch (Throwable $t) { echo "1364: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, "abc"); echo "1365: no error\n"; } catch (Throwable $t) { echo "1365: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, "5abc"); echo "1366: no error\n"; } catch (Throwable $t) { echo "1366: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, []); echo "1367: no error\n"; } catch (Throwable $t) { echo "1367: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, [1]); echo "1368: no error\n"; } catch (Throwable $t) { echo "1368: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, new stdClass); echo "1369: no error\n"; } catch (Throwable $t) { echo "1369: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, new S); echo "1370: no error\n"; } catch (Throwable $t) { echo "1370: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, 1, 1); echo "1371: no error\n"; } catch (Throwable $t) { echo "1371: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists([], false); echo "1372: no error\n"; } catch (Throwable $t) { echo "1372: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists([1], false); echo "1373: no error\n"; } catch (Throwable $t) { echo "1373: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists(new stdClass, false); echo "1374: no error\n"; } catch (Throwable $t) { echo "1374: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists("stdClass", []); echo "1375: no error\n"; } catch (Throwable $t) { echo "1375: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists("stdClass", [1]); echo "1376: no error\n"; } catch (Throwable $t) { echo "1376: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists("stdClass", new stdClass); echo "1377: no error\n"; } catch (Throwable $t) { echo "1377: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists("stdClass", new S); echo "1378: no error\n"; } catch (Throwable $t) { echo "1378: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists("stdClass", false, 1); echo "1379: no error\n"; } catch (Throwable $t) { echo "1379: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim([], " "); echo "1380: no error\n"; } catch (Throwable $t) { echo "1380: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim([1], " "); echo "1381: no error\n"; } catch (Throwable $t) { echo "1381: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim(new stdClass, " "); echo "1382: no error\n"; } catch (Throwable $t) { echo "1382: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim("a", []); echo "1383: no error\n"; } catch (Throwable $t) { echo "1383: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim("a", [1]); echo "1384: no error\n"; } catch (Throwable $t) { echo "1384: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim("a", new stdClass); echo "1385: no error\n"; } catch (Throwable $t) { echo "1385: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim("a", " ", 1); echo "1386: no error\n"; } catch (Throwable $t) { echo "1386: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ucfirst([]); echo "1387: no error\n"; } catch (Throwable $t) { echo "1387: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ucfirst([1]); echo "1388: no error\n"; } catch (Throwable $t) { echo "1388: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ucfirst(new stdClass); echo "1389: no error\n"; } catch (Throwable $t) { echo "1389: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ucfirst(); echo "1390: no error\n"; } catch (Throwable $t) { echo "1390: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ucfirst("a", 1); echo "1391: no error\n"; } catch (Throwable $t) { echo "1391: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = var_export(1, []); echo "1392: no error\n"; } catch (Throwable $t) { echo "1392: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = var_export(1, [1]); echo "1393: no error\n"; } catch (Throwable $t) { echo "1393: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = var_export(1, new stdClass); echo "1394: no error\n"; } catch (Throwable $t) { echo "1394: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = var_export(1, new S); echo "1395: no error\n"; } catch (Throwable $t) { echo "1395: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = var_export(1, true, 1); echo "1396: no error\n"; } catch (Throwable $t) { echo "1396: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant(""); echo "1403: no error\n"; } catch (Throwable $t) { echo "1403: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("abc"); echo "1404: no error\n"; } catch (Throwable $t) { echo "1404: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("5"); echo "1405: no error\n"; } catch (Throwable $t) { echo "1405: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("5abc"); echo "1406: no error\n"; } catch (Throwable $t) { echo "1406: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant(" 5"); echo "1407: no error\n"; } catch (Throwable $t) { echo "1407: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("5 "); echo "1408: no error\n"; } catch (Throwable $t) { echo "1408: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("1.5"); echo "1409: no error\n"; } catch (Throwable $t) { echo "1409: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant([]); echo "1410: no error\n"; } catch (Throwable $t) { echo "1410: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant([1]); echo "1411: no error\n"; } catch (Throwable $t) { echo "1411: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant(new stdClass); echo "1412: no error\n"; } catch (Throwable $t) { echo "1412: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant(); echo "1414: no error\n"; } catch (Throwable $t) { echo "1414: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("PHP_EOL", 1); echo "1415: no error\n"; } catch (Throwable $t) { echo "1415: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = defined([]); echo "1416: no error\n"; } catch (Throwable $t) { echo "1416: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = defined([1]); echo "1417: no error\n"; } catch (Throwable $t) { echo "1417: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = defined(new stdClass); echo "1418: no error\n"; } catch (Throwable $t) { echo "1418: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = defined(); echo "1419: no error\n"; } catch (Throwable $t) { echo "1419: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = defined("PHP_EOL", 1); echo "1420: no error\n"; } catch (Throwable $t) { echo "1420: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = function_exists([]); echo "1421: no error\n"; } catch (Throwable $t) { echo "1421: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = function_exists([1]); echo "1422: no error\n"; } catch (Throwable $t) { echo "1422: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = function_exists(new stdClass); echo "1423: no error\n"; } catch (Throwable $t) { echo "1423: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = function_exists(); echo "1424: no error\n"; } catch (Throwable $t) { echo "1424: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = function_exists("strlen", 1); echo "1425: no error\n"; } catch (Throwable $t) { echo "1425: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(null, false); echo "1426: no error\n"; } catch (Throwable $t) { echo "1426: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(false, false); echo "1427: no error\n"; } catch (Throwable $t) { echo "1427: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(true, false); echo "1428: no error\n"; } catch (Throwable $t) { echo "1428: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(0, false); echo "1429: no error\n"; } catch (Throwable $t) { echo "1429: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(-1, false); echo "1430: no error\n"; } catch (Throwable $t) { echo "1430: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(1.5, false); echo "1431: no error\n"; } catch (Throwable $t) { echo "1431: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(INF, false); echo "1432: no error\n"; } catch (Throwable $t) { echo "1432: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(NAN, false); echo "1433: no error\n"; } catch (Throwable $t) { echo "1433: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(1e20, false); echo "1434: no error\n"; } catch (Throwable $t) { echo "1434: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("", false); echo "1435: no error\n"; } catch (Throwable $t) { echo "1435: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("abc", false); echo "1436: no error\n"; } catch (Throwable $t) { echo "1436: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("5", false); echo "1437: no error\n"; } catch (Throwable $t) { echo "1437: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("5abc", false); echo "1438: no error\n"; } catch (Throwable $t) { echo "1438: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(" 5", false); echo "1439: no error\n"; } catch (Throwable $t) { echo "1439: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("5 ", false); echo "1440: no error\n"; } catch (Throwable $t) { echo "1440: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("1.5", false); echo "1441: no error\n"; } catch (Throwable $t) { echo "1441: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(new stdClass, false); echo "1442: no error\n"; } catch (Throwable $t) { echo "1442: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(new S, false); echo "1443: no error\n"; } catch (Throwable $t) { echo "1443: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array([1], []); echo "1444: no error\n"; } catch (Throwable $t) { echo "1444: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array([1], [1]); echo "1445: no error\n"; } catch (Throwable $t) { echo "1445: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array([1], new stdClass); echo "1446: no error\n"; } catch (Throwable $t) { echo "1446: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array([1], new S); echo "1447: no error\n"; } catch (Throwable $t) { echo "1447: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array([1], false, 1); echo "1448: no error\n"; } catch (Throwable $t) { echo "1448: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(null); echo "1449: no error\n"; } catch (Throwable $t) { echo "1449: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(false); echo "1450: no error\n"; } catch (Throwable $t) { echo "1450: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(true); echo "1451: no error\n"; } catch (Throwable $t) { echo "1451: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(0); echo "1452: no error\n"; } catch (Throwable $t) { echo "1452: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(-1); echo "1453: no error\n"; } catch (Throwable $t) { echo "1453: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(1.5); echo "1454: no error\n"; } catch (Throwable $t) { echo "1454: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(INF); echo "1455: no error\n"; } catch (Throwable $t) { echo "1455: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(NAN); echo "1456: no error\n"; } catch (Throwable $t) { echo "1456: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(1e20); echo "1457: no error\n"; } catch (Throwable $t) { echo "1457: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(""); echo "1458: no error\n"; } catch (Throwable $t) { echo "1458: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("abc"); echo "1459: no error\n"; } catch (Throwable $t) { echo "1459: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("5"); echo "1460: no error\n"; } catch (Throwable $t) { echo "1460: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("5abc"); echo "1461: no error\n"; } catch (Throwable $t) { echo "1461: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(" 5"); echo "1462: no error\n"; } catch (Throwable $t) { echo "1462: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("5 "); echo "1463: no error\n"; } catch (Throwable $t) { echo "1463: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("1.5"); echo "1464: no error\n"; } catch (Throwable $t) { echo "1464: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(new stdClass); echo "1465: no error\n"; } catch (Throwable $t) { echo "1465: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(new S); echo "1466: no error\n"; } catch (Throwable $t) { echo "1466: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count(); echo "1467: no error\n"; } catch (Throwable $t) { echo "1467: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count([1], 1); echo "1468: no error\n"; } catch (Throwable $t) { echo "1468: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = abs("x"); echo "1469: no error\n"; } catch (Throwable $t) { echo "1469: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill("x", 2, 0); echo "1470: no error\n"; } catch (Throwable $t) { echo "1470: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_fill(0, "x", 0); echo "1471: no error\n"; } catch (Throwable $t) { echo "1471: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_key_exists(0, "x"); echo "1472: no error\n"; } catch (Throwable $t) { echo "1472: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(new stdClass); echo "1473: no error\n"; } catch (Throwable $t) { echo "1473: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("abc"); echo "1474: no error\n"; } catch (Throwable $t) { echo "1474: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(null); echo "1475: no error\n"; } catch (Throwable $t) { echo "1475: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(-1); echo "1476: no error\n"; } catch (Throwable $t) { echo "1476: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("x"); echo "1477: no error\n"; } catch (Throwable $t) { echo "1477: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(1e20); echo "1478: no error\n"; } catch (Throwable $t) { echo "1478: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(new stdClass, 1); echo "1479: no error\n"; } catch (Throwable $t) { echo "1479: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("abc", 1); echo "1480: no error\n"; } catch (Throwable $t) { echo "1480: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(null, 1); echo "1481: no error\n"; } catch (Throwable $t) { echo "1481: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(-1, 1); echo "1482: no error\n"; } catch (Throwable $t) { echo "1482: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("x", 1); echo "1483: no error\n"; } catch (Throwable $t) { echo "1483: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys(1e20, 1); echo "1484: no error\n"; } catch (Throwable $t) { echo "1484: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_keys("x", 1, false); echo "1485: no error\n"; } catch (Throwable $t) { echo "1485: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_pop($v0); echo "1486: no error\n"; } catch (Throwable $t) { echo "1486: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_push($v0); echo "1487: no error\n"; } catch (Throwable $t) { echo "1487: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_push($v0); echo "1488: no error\n"; } catch (Throwable $t) { echo "1488: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_push($v0); echo "1489: no error\n"; } catch (Throwable $t) { echo "1489: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_push($v0); echo "1490: no error\n"; } catch (Throwable $t) { echo "1490: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_push($v0); echo "1491: no error\n"; } catch (Throwable $t) { echo "1491: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_push($v0); echo "1492: no error\n"; } catch (Throwable $t) { echo "1492: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_push($v0, 2); echo "1493: no error\n"; } catch (Throwable $t) { echo "1493: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(new stdClass); echo "1494: no error\n"; } catch (Throwable $t) { echo "1494: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("abc"); echo "1495: no error\n"; } catch (Throwable $t) { echo "1495: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(null); echo "1496: no error\n"; } catch (Throwable $t) { echo "1496: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(-1); echo "1497: no error\n"; } catch (Throwable $t) { echo "1497: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("x"); echo "1498: no error\n"; } catch (Throwable $t) { echo "1498: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse(1e20); echo "1499: no error\n"; } catch (Throwable $t) { echo "1499: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_reverse("x", false); echo "1500: no error\n"; } catch (Throwable $t) { echo "1500: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, new stdClass); echo "1501: no error\n"; } catch (Throwable $t) { echo "1501: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "abc"); echo "1502: no error\n"; } catch (Throwable $t) { echo "1502: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, null); echo "1503: no error\n"; } catch (Throwable $t) { echo "1503: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, -1); echo "1504: no error\n"; } catch (Throwable $t) { echo "1504: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "x"); echo "1505: no error\n"; } catch (Throwable $t) { echo "1505: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, 1e20); echo "1506: no error\n"; } catch (Throwable $t) { echo "1506: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_search(1, "x", false); echo "1507: no error\n"; } catch (Throwable $t) { echo "1507: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_shift($v0); echo "1508: no error\n"; } catch (Throwable $t) { echo "1508: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(new stdClass, 0); echo "1509: no error\n"; } catch (Throwable $t) { echo "1509: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("abc", 0); echo "1510: no error\n"; } catch (Throwable $t) { echo "1510: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(null, 0); echo "1511: no error\n"; } catch (Throwable $t) { echo "1511: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(-1, 0); echo "1512: no error\n"; } catch (Throwable $t) { echo "1512: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("x", 0); echo "1513: no error\n"; } catch (Throwable $t) { echo "1513: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(1e20, 0); echo "1514: no error\n"; } catch (Throwable $t) { echo "1514: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], []); echo "1515: no error\n"; } catch (Throwable $t) { echo "1515: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], new stdClass); echo "1516: no error\n"; } catch (Throwable $t) { echo "1516: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "abc"); echo "1517: no error\n"; } catch (Throwable $t) { echo "1517: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "x"); echo "1518: no error\n"; } catch (Throwable $t) { echo "1518: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 1e20); echo "1519: no error\n"; } catch (Throwable $t) { echo "1519: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(new stdClass, 0, 1); echo "1520: no error\n"; } catch (Throwable $t) { echo "1520: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("abc", 0, 1); echo "1521: no error\n"; } catch (Throwable $t) { echo "1521: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(null, 0, 1); echo "1522: no error\n"; } catch (Throwable $t) { echo "1522: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(-1, 0, 1); echo "1523: no error\n"; } catch (Throwable $t) { echo "1523: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("x", 0, 1); echo "1524: no error\n"; } catch (Throwable $t) { echo "1524: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice(1e20, 0, 1); echo "1525: no error\n"; } catch (Throwable $t) { echo "1525: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], [], 1); echo "1526: no error\n"; } catch (Throwable $t) { echo "1526: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], new stdClass, 1); echo "1527: no error\n"; } catch (Throwable $t) { echo "1527: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "abc", 1); echo "1528: no error\n"; } catch (Throwable $t) { echo "1528: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "x", 1); echo "1529: no error\n"; } catch (Throwable $t) { echo "1529: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 1e20, 1); echo "1530: no error\n"; } catch (Throwable $t) { echo "1530: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, []); echo "1531: no error\n"; } catch (Throwable $t) { echo "1531: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, new stdClass); echo "1532: no error\n"; } catch (Throwable $t) { echo "1532: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "abc"); echo "1533: no error\n"; } catch (Throwable $t) { echo "1533: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "x"); echo "1534: no error\n"; } catch (Throwable $t) { echo "1534: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, 1e20); echo "1535: no error\n"; } catch (Throwable $t) { echo "1535: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice("x", 0, 1, false); echo "1536: no error\n"; } catch (Throwable $t) { echo "1536: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], "x", 1, false); echo "1537: no error\n"; } catch (Throwable $t) { echo "1537: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_slice([1,2], 0, "x", false); echo "1538: no error\n"; } catch (Throwable $t) { echo "1538: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_sum("x"); echo "1539: no error\n"; } catch (Throwable $t) { echo "1539: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = array_unshift($v0); echo "1540: no error\n"; } catch (Throwable $t) { echo "1540: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = array_unshift($v0); echo "1541: no error\n"; } catch (Throwable $t) { echo "1541: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = array_unshift($v0); echo "1542: no error\n"; } catch (Throwable $t) { echo "1542: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = array_unshift($v0); echo "1543: no error\n"; } catch (Throwable $t) { echo "1543: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_unshift($v0); echo "1544: no error\n"; } catch (Throwable $t) { echo "1544: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = array_unshift($v0); echo "1545: no error\n"; } catch (Throwable $t) { echo "1545: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = array_unshift($v0, 2); echo "1546: no error\n"; } catch (Throwable $t) { echo "1546: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = array_values("x"); echo "1547: no error\n"; } catch (Throwable $t) { echo "1547: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = arsort($v0); echo "1548: no error\n"; } catch (Throwable $t) { echo "1548: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = arsort($v0); echo "1549: no error\n"; } catch (Throwable $t) { echo "1549: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = arsort($v0); echo "1550: no error\n"; } catch (Throwable $t) { echo "1550: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = arsort($v0); echo "1551: no error\n"; } catch (Throwable $t) { echo "1551: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = arsort($v0); echo "1552: no error\n"; } catch (Throwable $t) { echo "1552: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = arsort($v0); echo "1553: no error\n"; } catch (Throwable $t) { echo "1553: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = arsort($v0, 0); echo "1554: no error\n"; } catch (Throwable $t) { echo "1554: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = arsort($v0, "x"); echo "1555: no error\n"; } catch (Throwable $t) { echo "1555: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = asort($v0); echo "1556: no error\n"; } catch (Throwable $t) { echo "1556: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = asort($v0); echo "1557: no error\n"; } catch (Throwable $t) { echo "1557: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = asort($v0); echo "1558: no error\n"; } catch (Throwable $t) { echo "1558: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = asort($v0); echo "1559: no error\n"; } catch (Throwable $t) { echo "1559: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = asort($v0); echo "1560: no error\n"; } catch (Throwable $t) { echo "1560: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = asort($v0); echo "1561: no error\n"; } catch (Throwable $t) { echo "1561: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = asort($v0, 0); echo "1562: no error\n"; } catch (Throwable $t) { echo "1562: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = asort($v0, "x"); echo "1563: no error\n"; } catch (Throwable $t) { echo "1563: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ceil("x"); echo "1564: no error\n"; } catch (Throwable $t) { echo "1564: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = chr("x"); echo "1565: no error\n"; } catch (Throwable $t) { echo "1565: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists([]); echo "1566: no error\n"; } catch (Throwable $t) { echo "1566: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_exists(new stdClass); echo "1567: no error\n"; } catch (Throwable $t) { echo "1567: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements([]); echo "1568: no error\n"; } catch (Throwable $t) { echo "1568: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(null); echo "1569: no error\n"; } catch (Throwable $t) { echo "1569: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(-1); echo "1570: no error\n"; } catch (Throwable $t) { echo "1570: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_implements(1e20); echo "1571: no error\n"; } catch (Throwable $t) { echo "1571: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents([]); echo "1572: no error\n"; } catch (Throwable $t) { echo "1572: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(null); echo "1573: no error\n"; } catch (Throwable $t) { echo "1573: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(-1); echo "1574: no error\n"; } catch (Throwable $t) { echo "1574: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_parents(1e20); echo "1575: no error\n"; } catch (Throwable $t) { echo "1575: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses([]); echo "1576: no error\n"; } catch (Throwable $t) { echo "1576: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(null); echo "1577: no error\n"; } catch (Throwable $t) { echo "1577: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(-1); echo "1578: no error\n"; } catch (Throwable $t) { echo "1578: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = class_uses(1e20); echo "1579: no error\n"; } catch (Throwable $t) { echo "1579: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(new stdClass); echo "1580: no error\n"; } catch (Throwable $t) { echo "1580: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("abc"); echo "1581: no error\n"; } catch (Throwable $t) { echo "1581: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(null); echo "1582: no error\n"; } catch (Throwable $t) { echo "1582: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(-1); echo "1583: no error\n"; } catch (Throwable $t) { echo "1583: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("x"); echo "1584: no error\n"; } catch (Throwable $t) { echo "1584: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count(1e20); echo "1585: no error\n"; } catch (Throwable $t) { echo "1585: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count("x", 0); echo "1586: no error\n"; } catch (Throwable $t) { echo "1586: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = count([1], "x"); echo "1587: no error\n"; } catch (Throwable $t) { echo "1587: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = current("x"); echo "1588: no error\n"; } catch (Throwable $t) { echo "1588: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = end($v0); echo "1589: no error\n"; } catch (Throwable $t) { echo "1589: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists([]); echo "1590: no error\n"; } catch (Throwable $t) { echo "1590: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = enum_exists(new stdClass); echo "1591: no error\n"; } catch (Throwable $t) { echo "1591: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode([], "a,b"); echo "1592: no error\n"; } catch (Throwable $t) { echo "1592: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(new stdClass, "a,b"); echo "1593: no error\n"; } catch (Throwable $t) { echo "1593: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", []); echo "1594: no error\n"; } catch (Throwable $t) { echo "1594: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", new stdClass); echo "1595: no error\n"; } catch (Throwable $t) { echo "1595: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = explode(",", "a,b", "x"); echo "1596: no error\n"; } catch (Throwable $t) { echo "1596: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv("x", 2); echo "1597: no error\n"; } catch (Throwable $t) { echo "1597: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fdiv(1, "x"); echo "1598: no error\n"; } catch (Throwable $t) { echo "1598: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = floor("x"); echo "1599: no error\n"; } catch (Throwable $t) { echo "1599: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod("x", 2); echo "1600: no error\n"; } catch (Throwable $t) { echo "1600: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = fmod(1, "x"); echo "1601: no error\n"; } catch (Throwable $t) { echo "1601: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class("x"); echo "1602: no error\n"; } catch (Throwable $t) { echo "1602: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_class_methods("x"); echo "1603: no error\n"; } catch (Throwable $t) { echo "1603: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_object_vars("x"); echo "1604: no error\n"; } catch (Throwable $t) { echo "1604: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = get_parent_class("x"); echo "1605: no error\n"; } catch (Throwable $t) { echo "1605: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars([]); echo "1606: no error\n"; } catch (Throwable $t) { echo "1606: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars(new stdClass); echo "1607: no error\n"; } catch (Throwable $t) { echo "1607: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars([], 3); echo "1608: no error\n"; } catch (Throwable $t) { echo "1608: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars(new stdClass, 3); echo "1609: no error\n"; } catch (Throwable $t) { echo "1609: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", []); echo "1610: no error\n"; } catch (Throwable $t) { echo "1610: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", new stdClass); echo "1611: no error\n"; } catch (Throwable $t) { echo "1611: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "abc"); echo "1612: no error\n"; } catch (Throwable $t) { echo "1612: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "x"); echo "1613: no error\n"; } catch (Throwable $t) { echo "1613: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 1e20); echo "1614: no error\n"; } catch (Throwable $t) { echo "1614: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars([], 3, "UTF-8"); echo "1615: no error\n"; } catch (Throwable $t) { echo "1615: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars(new stdClass, 3, "UTF-8"); echo "1616: no error\n"; } catch (Throwable $t) { echo "1616: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", [], "UTF-8"); echo "1617: no error\n"; } catch (Throwable $t) { echo "1617: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", new stdClass, "UTF-8"); echo "1618: no error\n"; } catch (Throwable $t) { echo "1618: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "abc", "UTF-8"); echo "1619: no error\n"; } catch (Throwable $t) { echo "1619: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "x", "UTF-8"); echo "1620: no error\n"; } catch (Throwable $t) { echo "1620: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 1e20, "UTF-8"); echo "1621: no error\n"; } catch (Throwable $t) { echo "1621: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, []); echo "1622: no error\n"; } catch (Throwable $t) { echo "1622: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", 3, new stdClass); echo "1623: no error\n"; } catch (Throwable $t) { echo "1623: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = htmlspecialchars("a", "x", "UTF-8", true); echo "1624: no error\n"; } catch (Throwable $t) { echo "1624: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(new stdClass); echo "1625: no error\n"; } catch (Throwable $t) { echo "1625: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode("abc"); echo "1626: no error\n"; } catch (Throwable $t) { echo "1626: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(null); echo "1627: no error\n"; } catch (Throwable $t) { echo "1627: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(-1); echo "1628: no error\n"; } catch (Throwable $t) { echo "1628: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode("x"); echo "1629: no error\n"; } catch (Throwable $t) { echo "1629: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(1e20); echo "1630: no error\n"; } catch (Throwable $t) { echo "1630: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = implode(",", "x"); echo "1631: no error\n"; } catch (Throwable $t) { echo "1631: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, new stdClass); echo "1632: no error\n"; } catch (Throwable $t) { echo "1632: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "abc"); echo "1633: no error\n"; } catch (Throwable $t) { echo "1633: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, null); echo "1634: no error\n"; } catch (Throwable $t) { echo "1634: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, -1); echo "1635: no error\n"; } catch (Throwable $t) { echo "1635: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "x"); echo "1636: no error\n"; } catch (Throwable $t) { echo "1636: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, 1e20); echo "1637: no error\n"; } catch (Throwable $t) { echo "1637: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = in_array(1, "x", false); echo "1638: no error\n"; } catch (Throwable $t) { echo "1638: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv("x", 1); echo "1639: no error\n"; } catch (Throwable $t) { echo "1639: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intdiv(1, "x"); echo "1640: no error\n"; } catch (Throwable $t) { echo "1640: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists([]); echo "1641: no error\n"; } catch (Throwable $t) { echo "1641: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = interface_exists(new stdClass); echo "1642: no error\n"; } catch (Throwable $t) { echo "1642: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = intval(1, "x"); echo "1643: no error\n"; } catch (Throwable $t) { echo "1643: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, []); echo "1644: no error\n"; } catch (Throwable $t) { echo "1644: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_a(new stdClass, new stdClass); echo "1645: no error\n"; } catch (Throwable $t) { echo "1645: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_finite("x"); echo "1646: no error\n"; } catch (Throwable $t) { echo "1646: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, []); echo "1647: no error\n"; } catch (Throwable $t) { echo "1647: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = is_subclass_of(new stdClass, new stdClass); echo "1648: no error\n"; } catch (Throwable $t) { echo "1648: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, []); echo "1649: no error\n"; } catch (Throwable $t) { echo "1649: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, new stdClass); echo "1650: no error\n"; } catch (Throwable $t) { echo "1650: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "abc"); echo "1651: no error\n"; } catch (Throwable $t) { echo "1651: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "x"); echo "1652: no error\n"; } catch (Throwable $t) { echo "1652: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 1e20); echo "1653: no error\n"; } catch (Throwable $t) { echo "1653: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, "x", 512); echo "1654: no error\n"; } catch (Throwable $t) { echo "1654: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = json_encode(1, 0, "x"); echo "1655: no error\n"; } catch (Throwable $t) { echo "1655: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = key("x"); echo "1656: no error\n"; } catch (Throwable $t) { echo "1656: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = krsort($v0); echo "1657: no error\n"; } catch (Throwable $t) { echo "1657: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = krsort($v0); echo "1658: no error\n"; } catch (Throwable $t) { echo "1658: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = krsort($v0); echo "1659: no error\n"; } catch (Throwable $t) { echo "1659: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = krsort($v0); echo "1660: no error\n"; } catch (Throwable $t) { echo "1660: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = krsort($v0); echo "1661: no error\n"; } catch (Throwable $t) { echo "1661: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = krsort($v0); echo "1662: no error\n"; } catch (Throwable $t) { echo "1662: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = krsort($v0, 0); echo "1663: no error\n"; } catch (Throwable $t) { echo "1663: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = krsort($v0, "x"); echo "1664: no error\n"; } catch (Throwable $t) { echo "1664: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = ksort($v0); echo "1665: no error\n"; } catch (Throwable $t) { echo "1665: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = ksort($v0); echo "1666: no error\n"; } catch (Throwable $t) { echo "1666: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = ksort($v0); echo "1667: no error\n"; } catch (Throwable $t) { echo "1667: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = ksort($v0); echo "1668: no error\n"; } catch (Throwable $t) { echo "1668: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = ksort($v0); echo "1669: no error\n"; } catch (Throwable $t) { echo "1669: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = ksort($v0); echo "1670: no error\n"; } catch (Throwable $t) { echo "1670: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = ksort($v0, 0); echo "1671: no error\n"; } catch (Throwable $t) { echo "1671: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = ksort($v0, "x"); echo "1672: no error\n"; } catch (Throwable $t) { echo "1672: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim([]); echo "1673: no error\n"; } catch (Throwable $t) { echo "1673: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = ltrim(new stdClass); echo "1674: no error\n"; } catch (Throwable $t) { echo "1674: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max([]); echo "1675: no error\n"; } catch (Throwable $t) { echo "1675: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max(new stdClass); echo "1676: no error\n"; } catch (Throwable $t) { echo "1676: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max("abc"); echo "1677: no error\n"; } catch (Throwable $t) { echo "1677: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max(null); echo "1678: no error\n"; } catch (Throwable $t) { echo "1678: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max(-1); echo "1679: no error\n"; } catch (Throwable $t) { echo "1679: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max("x"); echo "1680: no error\n"; } catch (Throwable $t) { echo "1680: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = max(1e20); echo "1681: no error\n"; } catch (Throwable $t) { echo "1681: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min([]); echo "1682: no error\n"; } catch (Throwable $t) { echo "1682: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min(new stdClass); echo "1683: no error\n"; } catch (Throwable $t) { echo "1683: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min("abc"); echo "1684: no error\n"; } catch (Throwable $t) { echo "1684: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min(null); echo "1685: no error\n"; } catch (Throwable $t) { echo "1685: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min(-1); echo "1686: no error\n"; } catch (Throwable $t) { echo "1686: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min("x"); echo "1687: no error\n"; } catch (Throwable $t) { echo "1687: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = min(1e20); echo "1688: no error\n"; } catch (Throwable $t) { echo "1688: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = next($v0); echo "1689: no error\n"; } catch (Throwable $t) { echo "1689: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format([]); echo "1690: no error\n"; } catch (Throwable $t) { echo "1690: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(new stdClass); echo "1691: no error\n"; } catch (Throwable $t) { echo "1691: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("abc"); echo "1692: no error\n"; } catch (Throwable $t) { echo "1692: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("x"); echo "1693: no error\n"; } catch (Throwable $t) { echo "1693: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format([], 1); echo "1694: no error\n"; } catch (Throwable $t) { echo "1694: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(new stdClass, 1); echo "1695: no error\n"; } catch (Throwable $t) { echo "1695: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("abc", 1); echo "1696: no error\n"; } catch (Throwable $t) { echo "1696: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("x", 1); echo "1697: no error\n"; } catch (Throwable $t) { echo "1697: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, []); echo "1698: no error\n"; } catch (Throwable $t) { echo "1698: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, new stdClass); echo "1699: no error\n"; } catch (Throwable $t) { echo "1699: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "abc"); echo "1700: no error\n"; } catch (Throwable $t) { echo "1700: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "x"); echo "1701: no error\n"; } catch (Throwable $t) { echo "1701: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1e20); echo "1702: no error\n"; } catch (Throwable $t) { echo "1702: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format([], 1, "."); echo "1703: no error\n"; } catch (Throwable $t) { echo "1703: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(new stdClass, 1, "."); echo "1704: no error\n"; } catch (Throwable $t) { echo "1704: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("abc", 1, "."); echo "1705: no error\n"; } catch (Throwable $t) { echo "1705: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("x", 1, "."); echo "1706: no error\n"; } catch (Throwable $t) { echo "1706: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, [], "."); echo "1707: no error\n"; } catch (Throwable $t) { echo "1707: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, new stdClass, "."); echo "1708: no error\n"; } catch (Throwable $t) { echo "1708: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "abc", "."); echo "1709: no error\n"; } catch (Throwable $t) { echo "1709: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "x", "."); echo "1710: no error\n"; } catch (Throwable $t) { echo "1710: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1e20, "."); echo "1711: no error\n"; } catch (Throwable $t) { echo "1711: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, []); echo "1712: no error\n"; } catch (Throwable $t) { echo "1712: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, 1, new stdClass); echo "1713: no error\n"; } catch (Throwable $t) { echo "1713: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format("x", 1, ".", ","); echo "1714: no error\n"; } catch (Throwable $t) { echo "1714: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = number_format(1.5, "x", ".", ","); echo "1715: no error\n"; } catch (Throwable $t) { echo "1715: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = pos("x"); echo "1716: no error\n"; } catch (Throwable $t) { echo "1716: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = prev($v0); echo "1717: no error\n"; } catch (Throwable $t) { echo "1717: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf([]); echo "1718: no error\n"; } catch (Throwable $t) { echo "1718: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = printf(new stdClass); echo "1719: no error\n"; } catch (Throwable $t) { echo "1719: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = reset($v0); echo "1720: no error\n"; } catch (Throwable $t) { echo "1720: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round([]); echo "1721: no error\n"; } catch (Throwable $t) { echo "1721: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(new stdClass); echo "1722: no error\n"; } catch (Throwable $t) { echo "1722: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("abc"); echo "1723: no error\n"; } catch (Throwable $t) { echo "1723: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("x"); echo "1724: no error\n"; } catch (Throwable $t) { echo "1724: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round([], 0); echo "1725: no error\n"; } catch (Throwable $t) { echo "1725: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(new stdClass, 0); echo "1726: no error\n"; } catch (Throwable $t) { echo "1726: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("abc", 0); echo "1727: no error\n"; } catch (Throwable $t) { echo "1727: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("x", 0); echo "1728: no error\n"; } catch (Throwable $t) { echo "1728: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, []); echo "1729: no error\n"; } catch (Throwable $t) { echo "1729: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, new stdClass); echo "1730: no error\n"; } catch (Throwable $t) { echo "1730: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "abc"); echo "1731: no error\n"; } catch (Throwable $t) { echo "1731: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "x"); echo "1732: no error\n"; } catch (Throwable $t) { echo "1732: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 1e20); echo "1733: no error\n"; } catch (Throwable $t) { echo "1733: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round("x", 0, 1); echo "1734: no error\n"; } catch (Throwable $t) { echo "1734: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, "x", 1); echo "1735: no error\n"; } catch (Throwable $t) { echo "1735: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = round(1.5, 0, "x"); echo "1736: no error\n"; } catch (Throwable $t) { echo "1736: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = rsort($v0); echo "1737: no error\n"; } catch (Throwable $t) { echo "1737: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = rsort($v0); echo "1738: no error\n"; } catch (Throwable $t) { echo "1738: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = rsort($v0); echo "1739: no error\n"; } catch (Throwable $t) { echo "1739: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = rsort($v0); echo "1740: no error\n"; } catch (Throwable $t) { echo "1740: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = rsort($v0); echo "1741: no error\n"; } catch (Throwable $t) { echo "1741: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = rsort($v0); echo "1742: no error\n"; } catch (Throwable $t) { echo "1742: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = rsort($v0, 0); echo "1743: no error\n"; } catch (Throwable $t) { echo "1743: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = rsort($v0, "x"); echo "1744: no error\n"; } catch (Throwable $t) { echo "1744: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim([]); echo "1745: no error\n"; } catch (Throwable $t) { echo "1745: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = rtrim(new stdClass); echo "1746: no error\n"; } catch (Throwable $t) { echo "1746: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1; $r = settype($v0, "x"); echo "1747: no error\n"; } catch (Throwable $t) { echo "1747: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = new stdClass; $r = sort($v0); echo "1748: no error\n"; } catch (Throwable $t) { echo "1748: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "abc"; $r = sort($v0); echo "1749: no error\n"; } catch (Throwable $t) { echo "1749: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = null; $r = sort($v0); echo "1750: no error\n"; } catch (Throwable $t) { echo "1750: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = -1; $r = sort($v0); echo "1751: no error\n"; } catch (Throwable $t) { echo "1751: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = sort($v0); echo "1752: no error\n"; } catch (Throwable $t) { echo "1752: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = 1e20; $r = sort($v0); echo "1753: no error\n"; } catch (Throwable $t) { echo "1753: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = "x"; $r = sort($v0, 0); echo "1754: no error\n"; } catch (Throwable $t) { echo "1754: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $v0 = [1]; $r = sort($v0, "x"); echo "1755: no error\n"; } catch (Throwable $t) { echo "1755: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_hash("x"); echo "1756: no error\n"; } catch (Throwable $t) { echo "1756: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = spl_object_id("x"); echo "1757: no error\n"; } catch (Throwable $t) { echo "1757: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf([]); echo "1758: no error\n"; } catch (Throwable $t) { echo "1758: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sprintf(new stdClass); echo "1759: no error\n"; } catch (Throwable $t) { echo "1759: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = sqrt("x"); echo "1760: no error\n"; } catch (Throwable $t) { echo "1760: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad([], 3); echo "1761: no error\n"; } catch (Throwable $t) { echo "1761: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad(new stdClass, 3); echo "1762: no error\n"; } catch (Throwable $t) { echo "1762: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", []); echo "1763: no error\n"; } catch (Throwable $t) { echo "1763: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", new stdClass); echo "1764: no error\n"; } catch (Throwable $t) { echo "1764: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "abc"); echo "1765: no error\n"; } catch (Throwable $t) { echo "1765: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "x"); echo "1766: no error\n"; } catch (Throwable $t) { echo "1766: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 1e20); echo "1767: no error\n"; } catch (Throwable $t) { echo "1767: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad([], 3, "-"); echo "1768: no error\n"; } catch (Throwable $t) { echo "1768: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad(new stdClass, 3, "-"); echo "1769: no error\n"; } catch (Throwable $t) { echo "1769: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", [], "-"); echo "1770: no error\n"; } catch (Throwable $t) { echo "1770: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", new stdClass, "-"); echo "1771: no error\n"; } catch (Throwable $t) { echo "1771: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "abc", "-"); echo "1772: no error\n"; } catch (Throwable $t) { echo "1772: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "x", "-"); echo "1773: no error\n"; } catch (Throwable $t) { echo "1773: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 1e20, "-"); echo "1774: no error\n"; } catch (Throwable $t) { echo "1774: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, []); echo "1775: no error\n"; } catch (Throwable $t) { echo "1775: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, new stdClass); echo "1776: no error\n"; } catch (Throwable $t) { echo "1776: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", "x", "-", 0); echo "1777: no error\n"; } catch (Throwable $t) { echo "1777: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_pad("a", 3, "-", "x"); echo "1778: no error\n"; } catch (Throwable $t) { echo "1778: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos([], "a"); echo "1779: no error\n"; } catch (Throwable $t) { echo "1779: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos(new stdClass, "a"); echo "1780: no error\n"; } catch (Throwable $t) { echo "1780: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", []); echo "1781: no error\n"; } catch (Throwable $t) { echo "1781: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", new stdClass); echo "1782: no error\n"; } catch (Throwable $t) { echo "1782: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = strpos("ab", "a", "x"); echo "1783: no error\n"; } catch (Throwable $t) { echo "1783: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = str_repeat("a", "x"); echo "1784: no error\n"; } catch (Throwable $t) { echo "1784: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr([], 1); echo "1785: no error\n"; } catch (Throwable $t) { echo "1785: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr(new stdClass, 1); echo "1786: no error\n"; } catch (Throwable $t) { echo "1786: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", []); echo "1787: no error\n"; } catch (Throwable $t) { echo "1787: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", new stdClass); echo "1788: no error\n"; } catch (Throwable $t) { echo "1788: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "abc"); echo "1789: no error\n"; } catch (Throwable $t) { echo "1789: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "x"); echo "1790: no error\n"; } catch (Throwable $t) { echo "1790: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1e20); echo "1791: no error\n"; } catch (Throwable $t) { echo "1791: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", "x", 1); echo "1792: no error\n"; } catch (Throwable $t) { echo "1792: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = substr("abc", 1, "x"); echo "1793: no error\n"; } catch (Throwable $t) { echo "1793: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists([]); echo "1794: no error\n"; } catch (Throwable $t) { echo "1794: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trait_exists(new stdClass); echo "1795: no error\n"; } catch (Throwable $t) { echo "1795: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim([]); echo "1796: no error\n"; } catch (Throwable $t) { echo "1796: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = trim(new stdClass); echo "1797: no error\n"; } catch (Throwable $t) { echo "1797: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = constant("x"); echo "1798: no error\n"; } catch (Throwable $t) { echo "1798: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(new stdClass); echo "1799: no error\n"; } catch (Throwable $t) { echo "1799: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("abc"); echo "1800: no error\n"; } catch (Throwable $t) { echo "1800: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(null); echo "1801: no error\n"; } catch (Throwable $t) { echo "1801: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(-1); echo "1802: no error\n"; } catch (Throwable $t) { echo "1802: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("x"); echo "1803: no error\n"; } catch (Throwable $t) { echo "1803: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array(1e20); echo "1804: no error\n"; } catch (Throwable $t) { echo "1804: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_to_array("x", false); echo "1805: no error\n"; } catch (Throwable $t) { echo "1805: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
try { $r = iterator_count("x"); echo "1806: no error\n"; } catch (Throwable $t) { echo "1806: ", get_class($t), ": ", $t->getMessage(), " ", $t->getLine(), " ", count($t->getTrace()), "\n"; }
