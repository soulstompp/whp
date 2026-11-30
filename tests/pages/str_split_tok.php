<?php
try { echo "1: "; var_dump(str_split("abcdef", 4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "2: "; var_dump(str_split("abcdef")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "3: "; var_dump(str_split("")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "4: "; var_dump(str_split("", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "5: "; var_dump(str_split("abc", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "6: "; var_dump(str_split("abc", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "7: "; var_dump(str_split("abc", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "8: "; var_dump(str_split("abc", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "9: "; var_dump(str_split("a\x00b\xff", 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "10: "; var_dump(str_split("abc", PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "11: "; var_dump(str_split("", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "12: "; var_dump(str_split(12345, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "13: "; var_dump(strtok("This is\tan example\nstring", " \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "14: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "15: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "16: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "17: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "18: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "19: "; var_dump(strtok(" \n\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "20: "; var_dump(strtok("/something", "/")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "21: "; var_dump(strtok("/")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "22: "; var_dump(strtok("a,,b,", ",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "23: "; var_dump(strtok(",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "24: "; var_dump(strtok(",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "25: "; var_dump(strtok(",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "26: "; var_dump(strtok("", ",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "27: "; var_dump(strtok(",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "28: "; var_dump(strtok("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "29: "; var_dump(strtok("")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "30: "; var_dump(strtok("x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "31: "; var_dump(strtok("a b", " ")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "32: "; var_dump(strtok("a,b c", ",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "33: "; var_dump(strtok(" ")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "34: "; var_dump(strtok(",")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "35: "; var_dump(strtok("a\x00b\x00", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "36: "; var_dump(strtok("\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "37: "; var_dump(strtok("\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "38: "; var_dump(strtok("x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "39: "; var_dump(strtok("ab", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "40: "; var_dump(strtok("x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "41: "; var_dump(strtok("x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "42: "; var_dump(strtok("a.b", ".")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "43: "; var_dump(strtok(".", null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "44: "; var_dump(strtok(".")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "45: "; var_dump(strtok("x y", null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "46: "; var_dump(strtok("key=value;k2=v2", "=")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "47: "; var_dump(strtok(";")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "48: "; var_dump(strtok("=")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "49: "; var_dump(strtok(";")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "50: "; var_dump(strtok(";")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "51: "; var_dump(strtok(123, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "52: "; var_dump(strtok(2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
function tok() { return strtok("|"); }
try { echo "53: "; var_dump(strtok("p|q|r", "|")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "54: "; var_dump(tok()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "55: "; var_dump(tok()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "56: "; var_dump(tok()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "57: "; var_dump(str_rot13("Hello, World!")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "58: "; var_dump(str_rot13("NOPQRSTUVWXYZABCDEFGHIJKLMnopqrstuvwxyzabcdefghijklm")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "59: "; var_dump(str_rot13("")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "60: "; var_dump(str_rot13("\x00\xC4\xff@[`{")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "61: "; var_dump(str_rot13(str_rot13("Round trip"))); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "62: "; var_dump(strrev("abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "63: "; var_dump(strrev("")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "64: "; var_dump(strrev("a\x00b\xff")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "65: "; var_dump(strrev("caf\xc3\xa9")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "66: "; var_dump(strrev(123)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "67: "; var_dump(chop("abc  \n")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "68: "; var_dump(chop("abcxx", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "69: "; var_dump(chop("abc", "a..c")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "70: "; var_dump(chop("\x00abc\x00\t")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "71: "; var_dump(chop("")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "72: "; var_dump(chop("xxx", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "73: "; var_dump(join(",", [1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "74: "; var_dump(join([1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "75: "; var_dump(join(", ", ["a", "b", "c"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "76: "; var_dump(join("", [])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "77: "; var_dump(join("-", [1.5, true, false, null, "s"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "78: "; var_dump(join(",", null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "79: "; var_dump(join(",", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "80: "; var_dump(join([], [])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "81: "; var_dump(join("\x00", ["a", "b"])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
