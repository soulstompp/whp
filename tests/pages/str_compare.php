<?php
try { echo "1: "; var_dump(strcasecmp("Hello", "hellO")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "2: "; var_dump(strcasecmp("a", "B")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "3: "; var_dump(strcasecmp("B", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "4: "; var_dump(strcasecmp("\xC4", "\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "5: "; var_dump(strcasecmp("\xE4", "\xC4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "6: "; var_dump(strcasecmp("ab", "abcd")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "7: "; var_dump(strcasecmp("abcd", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "8: "; var_dump(strcasecmp("a", "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "9: "; var_dump(strcasecmp("[", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "10: "; var_dump(strcasecmp("[", "A")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "11: "; var_dump(strcasecmp("@", "`")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "12: "; var_dump(strcasecmp("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "13: "; var_dump(strcasecmp("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "14: "; var_dump(strcasecmp("a\x00b", "A\x00B")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "15: "; var_dump(strcasecmp("a\x00b", "A\x00C")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "16: "; var_dump(strcasecmp("\xff", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "17: "; var_dump(strcasecmp("Z", "z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "18: "; var_dump(strncasecmp("abcd", "a", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "19: "; var_dump(strncasecmp("\xC4x", "\xE4y", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "20: "; var_dump(strncasecmp("abcd", "ABCE", 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "21: "; var_dump(strncasecmp("abcd", "ABCE", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "22: "; var_dump(strncasecmp("ABC", "abd", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "23: "; var_dump(strncasecmp("ab", "AB", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "24: "; var_dump(strncasecmp("abc", "abd", PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "25: "; var_dump(strncasecmp("abc", "abd", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "26: "; var_dump(strncasecmp("abc", "abd", PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "27: "; var_dump(strncmp("abc", "abd", 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "28: "; var_dump(strncmp("abc", "abd", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "29: "; var_dump(strncmp("abc", "abd", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "30: "; var_dump(strncmp("ab", "abc", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "31: "; var_dump(strncmp("abcd", "ab", 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "32: "; var_dump(strncmp("abcd", "ab", 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "33: "; var_dump(strncmp("a", "c", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "34: "; var_dump(strncmp("", "", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "35: "; var_dump(strncmp("a", "A", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "36: "; var_dump(strncmp("\xff", "\x01", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "37: "; var_dump(strncmp("a\x00", "a", 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "38: "; var_dump(strnatcmp("img12", "img10")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "39: "; var_dump(strnatcmp("img2", "img10")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "40: "; var_dump(strnatcmp("a", "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "41: "; var_dump(strnatcmp("b", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "42: "; var_dump(strnatcmp("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "43: "; var_dump(strnatcmp("a", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "44: "; var_dump(strnatcmp("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "45: "; var_dump(strnatcmp("x01", "x1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "46: "; var_dump(strnatcmp("1.5", "1.10")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "47: "; var_dump(strnatcmp(" 5", "5")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "48: "; var_dump(strnatcmp("A1", "a1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "49: "; var_dump(strnatcasecmp("A1", "a01")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "50: "; var_dump(strnatcasecmp("abc", "ABD")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "51: "; var_dump(strnatcasecmp("IMG12", "img10")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "52: "; var_dump(strnatcasecmp("\xC4", "\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "53: "; var_dump(substr_compare("abcde", "bc", 1, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "54: "; var_dump(substr_compare("abcde", "BC", 1, 2, true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "55: "; var_dump(substr_compare("abcde", "bc", -10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "56: "; var_dump(substr_compare("abcde", "bc", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "57: "; var_dump(substr_compare("abcde", "bc", 6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "58: "; var_dump(substr_compare("abcde", "bc", 1, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "59: "; var_dump(substr_compare("abcde", "bc", 1, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "60: "; var_dump(substr_compare("abcde", "bd", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "61: "; var_dump(substr_compare("abcde", "", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "62: "; var_dump(substr_compare("abcde", "cde", -3, 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "63: "; var_dump(substr_compare("abcde", "", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "64: "; var_dump(substr_compare("abcde", "BD", 1, 2, true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "65: "; var_dump(substr_compare("abcde", "bcz", 1, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "66: "; var_dump(substr_compare("ab", "abcd", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "67: "; var_dump(substr_compare("abcd", "ab", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "68: "; var_dump(substr_compare("abcd", "a", 0, 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "69: "; var_dump(substr_compare("abcde", "ZZ", 1, null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "70: "; var_dump(substr_compare("\xC4", "\xE4", 0, 1, true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "71: "; var_dump(substr_compare("abc", "a", 0, 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "72: "; var_dump(substr_compare("a", "b", 5, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "73: "; var_dump(substr_compare("abc", "c", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "74: "; var_dump(substr_compare("abc", "C", -1, null, true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "75: "; var_dump(substr_compare("abc", "abc", PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "76: "; var_dump(substr_compare("abc", "abc", 0, PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "77: "; var_dump(substr_compare("a\x00b", "\x00B", 1, 2, true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "78: "; var_dump(substr_compare("", "", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "79: "; var_dump(substr_compare("", "a", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
