<?php
try { echo "1: "; var_dump(strstr("user@example.com", "@")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "2: "; var_dump(strstr("user@example.com", "@", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "3: "; var_dump(strstr("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "4: "; var_dump(strstr("abc", "", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "5: "; var_dump(strstr("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "6: "; var_dump(strstr("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "7: "; var_dump(strstr("abc", "z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "8: "; var_dump(strstr("abcabc", "bc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "9: "; var_dump(strstr("a\x00b\x00c", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "10: "; var_dump(strstr("a\x00b\x00c", "\x00", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "11: "; var_dump(strstr("caf\xc3\xa9!", "\xa9")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "12: "; var_dump(strstr("ab", "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "13: "; var_dump(strchr("abcb", "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "14: "; var_dump(strchr("abcb", "b", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "15: "; var_dump(strchr("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "16: "; var_dump(stristr("USER@EXAMPLE.COM", "e")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "17: "; var_dump(stristr("USER@EXAMPLE.COM", "e", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "18: "; var_dump(stristr("ABC", "", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "19: "; var_dump(stristr("aBc", "BC")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "20: "; var_dump(stristr("ab\xC4", "\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "21: "; var_dump(stristr("ab\xC4", "\xC4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "22: "; var_dump(stristr("[x]", "{")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "23: "; var_dump(stristr("Z", "z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "24: "; var_dump(strrchr("a/b/c", "/")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "25: "; var_dump(strrchr("a/b/c", "/x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "26: "; var_dump(strrchr("a/b/c", "/", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "27: "; var_dump(strrchr("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "28: "; var_dump(strrchr("a\x00b", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "29: "; var_dump(strrchr("a\x00b\x00c", "", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "30: "; var_dump(strrchr("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "31: "; var_dump(strrchr("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "32: "; var_dump(strrchr("abcb", "bz")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "33: "; var_dump(strrchr("abc", "z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "34: "; var_dump(strrchr("\xff\xfe\xff", "\xff")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "35: "; var_dump(strpbrk("This is a test", "st")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "36: "; var_dump(strpbrk("This is a test", "T")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "37: "; var_dump(strpbrk("abc", "z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "38: "; var_dump(strpbrk("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "39: "; var_dump(strpbrk("a..z", "a..b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "40: "; var_dump(strpbrk("xyz.", "a..z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "41: "; var_dump(strpbrk("a\x00b", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "42: "; var_dump(strpbrk("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "43: "; var_dump(stripos("HELLO", "l")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "44: "; var_dump(stripos("HELLO", "l", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "45: "; var_dump(stripos("Hello", "", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "46: "; var_dump(stripos("Hello", "", 6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "47: "; var_dump(stripos("Hello", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "48: "; var_dump(stripos("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "49: "; var_dump(stripos("", "", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "50: "; var_dump(stripos("abc", "C", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "51: "; var_dump(stripos("abc", "", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "52: "; var_dump(stripos("abc", "", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "53: "; var_dump(stripos("abc", "a", -4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "54: "; var_dump(stripos("\xC4", "\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "55: "; var_dump(stripos("x\xC4", "\xC4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "56: "; var_dump(stripos("ABCabc", "cA")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "57: "; var_dump(stripos("@[`{", "{")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "58: "; var_dump(stripos("aaa", "AA", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "59: "; var_dump(stripos("aaa", "AA", 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "60: "; var_dump(stripos("abc", "a", PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "61: "; var_dump(stripos("abc", "a", PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "62: "; var_dump(strrpos("hello", "l")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "63: "; var_dump(strrpos("hello", "l", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "64: "; var_dump(strrpos("hello", "l", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "65: "; var_dump(strrpos("hello", "l", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "66: "; var_dump(strrpos("hello", "l", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "67: "; var_dump(strrpos("hello", "l", 6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "68: "; var_dump(strrpos("hello", "l", -6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "69: "; var_dump(strrpos("hello", "l", -5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "70: "; var_dump(strrpos("hello", "", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "71: "; var_dump(strrpos("hello", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "72: "; var_dump(strrpos("hello", "", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "73: "; var_dump(strrpos("hello", "", -5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "74: "; var_dump(strrpos("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "75: "; var_dump(strrpos("", "", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "76: "; var_dump(strrpos("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "77: "; var_dump(strrpos("abcabc", "abc", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "78: "; var_dump(strrpos("abcabc", "abc", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "79: "; var_dump(strrpos("abcabc", "abc", -4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "80: "; var_dump(strrpos("aXa", "Xa", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "81: "; var_dump(strrpos("aXa", "aXa", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "82: "; var_dump(strrpos("aXa", "aXa", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "83: "; var_dump(strrpos("abcd", "cd", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "84: "; var_dump(strrpos("abcd", "cd", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "85: "; var_dump(strrpos("abcd", "d", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "86: "; var_dump(strrpos("abcd", "cd", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "87: "; var_dump(strrpos("abcd", "abcde")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "88: "; var_dump(strrpos("abcd", "abcde", -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "89: "; var_dump(strrpos("aaaa", "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "90: "; var_dump(strrpos("a\x00a\x00", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "91: "; var_dump(strrpos("ab", "b", PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "92: "; var_dump(strrpos("ab", "b", PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "93: "; var_dump(strrpos("Hello", "h")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "94: "; var_dump(strripos("HELLO", "L", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "95: "; var_dump(strripos("hello", "LL", -6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "96: "; var_dump(strripos("ABCABC", "bc", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "97: "; var_dump(strripos("ABCABC", "bc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "98: "; var_dump(strripos("ABCABC", "bc", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "99: "; var_dump(strripos("\xC4\xE4", "\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "100: "; var_dump(strripos("\xC4\xE4", "\xC4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "101: "; var_dump(strripos("abc", "", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "102: "; var_dump(strripos("abc", "x", 4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "103: "; var_dump(substr_count("aaa", "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "104: "; var_dump(substr_count("hello", "l", -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "105: "; var_dump(substr_count("hello", "l", 1, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "106: "; var_dump(substr_count("hello", "l", 6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "107: "; var_dump(substr_count("hello", "l", 1, 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "108: "; var_dump(substr_count("hello", "l", 5, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "109: "; var_dump(substr_count("hello", "l", -6)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "110: "; var_dump(substr_count("hello", "l", -5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "111: "; var_dump(substr_count("hello", "l", 2, -4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "112: "; var_dump(substr_count("hello", "l", 2, -3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "113: "; var_dump(substr_count("abc", "b", -2, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "114: "; var_dump(substr_count("abc", "b", -2, 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "115: "; var_dump(substr_count("a", "", 9)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "116: "; var_dump(substr_count("a", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "117: "; var_dump(substr_count("", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "118: "; var_dump(substr_count("abcabc", "abc", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "119: "; var_dump(substr_count("abcabc", "abc", 1, 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "120: "; var_dump(substr_count("a\x00a\x00", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "121: "; var_dump(substr_count("ABab", "ab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "122: "; var_dump(substr_count("hello", "l", 0, null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "123: "; var_dump(substr_count("hello", "l", PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "124: "; var_dump(substr_count("hello", "l", 0, PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "125: "; var_dump(substr_count("hello", "l", 0, PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "126: "; var_dump(strspn("42 is the answer", "1234567890")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "127: "; var_dump(strspn("foo", "o", 1, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "128: "; var_dump(strspn("foo", "o", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "129: "; var_dump(strspn("foo", "o", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "130: "; var_dump(strspn("foo", "o", 1, -5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "131: "; var_dump(strspn("foo", "o", -10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "132: "; var_dump(strspn("foo", "o", 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "133: "; var_dump(strspn("foo", "o", 1, 10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "134: "; var_dump(strspn("foo", "a..z")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "135: "; var_dump(strspn("abcdef", "abcdef", 2, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "136: "; var_dump(strspn("abcdef", "abcdef", PHP_INT_MIN, PHP_INT_MIN)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "137: "; var_dump(strspn("abcdef", "abcdef", PHP_INT_MAX, PHP_INT_MAX)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "138: "; var_dump(strspn("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "139: "; var_dump(strspn("abc", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "140: "; var_dump(strspn("\x00\x00a", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "141: "; var_dump(strspn("aAb", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "142: "; var_dump(strspn("foo", "o", 1, null)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "143: "; var_dump(strcspn("abcd", "cd")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "144: "; var_dump(strcspn("abcd", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "145: "; var_dump(strcspn("hello", "l", -4, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "146: "; var_dump(strcspn("", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "147: "; var_dump(strcspn("abc", "", 1, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "148: "; var_dump(strcspn("abc", "x", 4)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "149: "; var_dump(strcspn("abc", "x", 4, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "150: "; var_dump(strcspn("abcdef", "x", -2, -1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "151: "; var_dump(strcspn("abcdef", "x", 2, -10)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "152: "; var_dump(strcspn("a\x00b", "\x00")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "153: "; var_dump(strcspn("\xff\xfe", "\xfe")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "154: "; var_dump(strripos("x\x80y", "\x80")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "155: "; var_dump(strripos("x\xffy", "\xff", -2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "156: "; var_dump(strripos("x\x7fy", "\x7f")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "157: "; var_dump(strripos("\xC4\xE4", "\xC4\xE4")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "158: "; var_dump(strripos("ab", "\xff", 5)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "159: "; var_dump(strrpos("x\xffy", "\xff")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
