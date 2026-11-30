<?php
$c = "unset";
try { echo "1: "; var_dump(str_replace("a", "b", "banana", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "2: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "3: "; var_dump(str_replace(["a", "n"], ["1"], "banana", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "4: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "5: "; var_dump(str_replace(["a", "b"], "x", ["k" => "abc", 5 => "bbb", "z" => 7, "n" => null, "f" => 1.5, "t" => true, "e" => false], $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "6: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "7: "; var_dump(str_replace("a", ["x"], "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "8: "; var_dump(str_replace(["a", "b"], ["b", "c"], "ab", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "9: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "10: "; var_dump(str_replace("", "x", "abc", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "11: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "12: "; var_dump(str_replace(["", "a"], "x", "abc", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "13: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "14: "; var_dump(str_replace(["", "a"], ["1", "2"], "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "15: "; var_dump(str_ireplace("A", "x", "aAbB\xC4\xE4", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "16: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "17: "; var_dump(str_ireplace(["\xC4"], "x", "\xE4", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "18: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "19: "; var_dump(str_ireplace("\xC4", "x", "\xC4\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "20: "; var_dump(str_replace("aa", "a", "aaaa", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "21: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "22: "; var_dump(str_replace(1, 2, 111, $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "23: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "24: "; var_dump(str_replace([1 => "a", 0 => "b"], [0 => "1", 1 => "2"], "ab", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "25: "; var_dump(str_replace(["a" => "a"], ["x" => "X"], "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "26: "; var_dump(str_replace("a", "b", [], $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "27: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "28: "; var_dump(str_replace([], [], "abc", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "29: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "30: "; var_dump(str_replace([1, 2.5, true, null, false], "x", "1 2.5 1 ", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "31: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "32: "; var_dump(str_replace(["a"], [1, 2], "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "33: "; var_dump(str_replace(["a"], [null], "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "34: "; var_dump(str_replace(["a"], [true], "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "35: "; var_dump(str_replace(["a"], [1.0], "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "36: "; var_dump(str_replace("a", "b", "", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "37: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "38: "; var_dump(str_replace("", "b", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "39: "; var_dump(str_replace(["ab", "a"], ["X", "Y"], "aab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "40: "; var_dump(str_replace(["a", "ab"], ["X", "Y"], "aab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "41: "; var_dump(str_ireplace(["AB", "a"], ["X", "Y"], "aAb", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "42: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "43: "; var_dump(str_replace("a", "b", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "44: "; var_dump(str_replace("a", "b", 1.5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "45: "; var_dump(str_replace("a", "b", new stdClass)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "46: "; var_dump(str_replace(["a"], "b", ["x" => new stdClass])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "47: "; var_dump(str_replace("\x00", "0", "a\x00b\x00", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "48: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "49: "; var_dump(str_ireplace("", "b", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "50: "; var_dump(str_ireplace("é", "e", "É")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "51: "; var_dump(str_replace(["a", "a"], ["b", "c"], "a", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "52: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "53: "; var_dump(str_replace(["b", "a"], ["a", "b"], "ab", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "54: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "55: "; var_dump(str_ireplace("aa", "b", "AaAaA")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "56: "; var_dump(str_replace("ab", "", "aabbab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "57: "; var_dump(str_replace(["a", "b"], "", "abab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "58: "; var_dump(str_replace("x", "y", "zzz", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "59: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$d = [1, 2];
try { echo "60: "; var_dump(str_replace("a", "b", "aaa", $d)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "61: "; var_dump($d); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "62: "; var_dump(str_replace(subject: "aba", search: "a", replace: "c", count: $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "63: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "64: "; var_dump(str_ireplace(["Hello", "WORLD"], ["Bye", "All"], "hello world, HELLO WORLD", $c)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "65: "; var_dump($c); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "66: "; var_dump(strtr("Hi all", "ai", "eo")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "67: "; var_dump(strtr("Hi all", "ai", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "68: "; var_dump(strtr("Hi all", ["Hi" => "Hello", "all" => "everyone", "H" => "J"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "69: "; var_dump(strtr("Hi all", [])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "70: "; var_dump(strtr("abc", ["a" => 1, "b" => null, "c" => true])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "71: "; var_dump(strtr("123", [1 => "one", 23 => "x"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "72: "; var_dump(strtr("abc", "ab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "73: "; var_dump(strtr("abc", ["a" => "b"], "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "74: "; var_dump(strtr("abc", ["a" => new stdClass])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "75: "; var_dump(strtr("", ["a" => "b"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "76: "; var_dump(strtr("abc", "abc", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "77: "; var_dump(strtr("abc", 12, 34)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "78: "; var_dump(strtr("abc", ["a" => "x", "A" => "y"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "79: "; var_dump(strtr("aaa", ["a" => "b", "aa" => "c"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "80: "; var_dump(strtr("abc", ["a" => "x", "ab" => "y", "abc" => "z", "bc" => "w"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "81: "; var_dump(strtr("abcabc", ["b" => "", "c" => "C"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "82: "; var_dump(strtr("aaa", "a", "bc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "83: "; var_dump(strtr("abc", "abc", "xy")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "84: "; var_dump(strtr("abc", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "85: "; var_dump(strtr("abc", new stdClass)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "86: "; var_dump(strtr("a\x00b", "\x00", "\xff")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "87: "; var_dump(strtr("a\x00b", ["\x00" => "NUL"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "88: "; var_dump(strtr("hello", ["l" => "L", "ll" => "[ll]", "hello" => "HI", "hell" => "x"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "89: "; var_dump(strtr(123, "1", "9")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "90: "; var_dump(substr_replace("Hello", "J", 0, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "91: "; var_dump(substr_replace("Hello", "J", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "92: "; var_dump(substr_replace("Hello", "J", 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "93: "; var_dump(substr_replace("Hello", "J", -10, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "94: "; var_dump(substr_replace("Hello", "J", 1, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "95: "; var_dump(substr_replace("Hello", "J", 3, -4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "96: "; var_dump(substr_replace("Hello", "J", 1, null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "97: "; var_dump(substr_replace("Hello", "J", 1, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "98: "; var_dump(substr_replace(["a" => "Hello", "b" => "World"], "J", 0, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "99: "; var_dump(substr_replace(["Hello", "World"], ["J", "K"], [0, 1], [1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "100: "; var_dump(substr_replace(["Hello", "World", "Third"], ["J"], [0], [1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "101: "; var_dump(substr_replace(["Hello", "World"], "J", [1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "102: "; var_dump(substr_replace("Hello", ["J", "K"], 1, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "103: "; var_dump(substr_replace("Hello", "J", [1, 2], 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "104: "; var_dump(substr_replace("Hello", "J", 1, [1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "105: "; var_dump(substr_replace("Hello", "J", [1], [1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "106: "; var_dump(substr_replace([], "J", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "107: "; var_dump(substr_replace(["H", 5, 1.5, null, true], "J", 0, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "108: "; var_dump(substr_replace(["Hello"], [], 0, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "109: "; var_dump(substr_replace(["Hello", "x"], "J", ["a" => 1, "b" => 0], ["q" => 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "110: "; var_dump(substr_replace("Hello", "J", "1", "2")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "111: "; var_dump(substr_replace(["Hello"], ["J"], [1], null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "112: "; var_dump(substr_replace("Hello", [], 1, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "113: "; var_dump(substr_replace("Hello", ["J", "K"], [1, 2], [1, 1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "114: "; var_dump(substr_replace(["Hello"], "J", ["1"], ["2"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "115: "; var_dump(substr_replace(["Hello"], "J", ["x"], ["2x"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "116: "; var_dump(substr_replace(["Hello"], "J", [1.7], [null])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "117: "; var_dump(substr_replace(["Hello"], "J", [true], [false])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "118: "; var_dump(substr_replace(["Hello"], "J", [[1]], [1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "119: "; var_dump(substr_replace(["Hello"], [1, null], [0], [1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "120: "; var_dump(substr_replace(["Hello"], "J", [" 1"], [1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "121: "; var_dump(substr_replace(["Hello"], "J", [PHP_INT_MIN], [PHP_INT_MIN])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "122: "; var_dump(substr_replace("Hello", "J", PHP_INT_MIN, PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "123: "; var_dump(substr_replace("Hello", "J", PHP_INT_MAX, PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "124: "; var_dump(substr_replace("", "x", 0, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "125: "; var_dump(substr_replace("abc", "x", -1, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "126: "; var_dump(substr_replace("a\x00c", "\xff", 1, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "127: "; var_dump(substr_replace(["abc", 5], [1], 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "128: "; var_dump(substr_replace("Hello", "J", 1.0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
