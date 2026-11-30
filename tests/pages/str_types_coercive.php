<?php
class T { function __toString(): string { return "Ab"; } }
class N {}
try { echo "1: "; var_dump(strcasecmp(10, "10")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "2: "; var_dump(strcasecmp(1.5, "1.5")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "3: "; var_dump(strcasecmp(true, "1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "4: "; var_dump(strcasecmp(false, "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "5: "; var_dump(strncmp("abc", "abd", "2")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "6: "; var_dump(strncmp("abc", "abd", 2.0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "7: "; var_dump(strncmp("abc", "abd", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "8: "; var_dump(strncmp("abc", "abd", " 2")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "9: "; var_dump(strncmp("abc", "abd", "2 ")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "10: "; var_dump(strncmp("abc", "abd", "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "11: "; var_dump(strncmp("abc", "abd", [])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "12: "; var_dump(strncmp("abc", "abd", new N)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "13: "; var_dump(strrpos("hello", "l", "1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "14: "; var_dump(strrpos("hello", "l", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "15: "; var_dump(stripos(12345, 3)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "16: "; var_dump(stripos(new T, "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "17: "; var_dump(stristr(new T, "B", 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "18: "; var_dump(stristr("aBc", new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "19: "; var_dump(strstr("abc", "b", "1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "20: "; var_dump(strstr("abc", "b", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "21: "; var_dump(strstr("abc", "b", [])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "22: "; var_dump(strrchr(123, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "23: "; var_dump(strpbrk(3.25, ".")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "24: "; var_dump(strspn(112233, "12", "1", "3")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "25: "; var_dump(strcspn("abc", new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "26: "; var_dump(substr_count(1111, 11)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "27: "; var_dump(substr_count("aaa", "a", true)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "28: "; var_dump(substr_compare(12345, 34, 2)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "29: "; var_dump(substr_compare("abc", "ABC", 0, null, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "30: "; var_dump(substr_compare("abc", "ABC", 0, "3", "")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "31: "; var_dump(str_split(123, "1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "32: "; var_dump(str_split(new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "33: "; var_dump(strrev(new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "34: "; var_dump(str_rot13(new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "35: "; var_dump(str_rot13(1e100)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "36: "; var_dump(strtok(new T, "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "37: "; var_dump(chop(new T, "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "38: "; var_dump(join(new T, [1, 2])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "39: "; var_dump(join(",", [new T, 1])); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "40: "; var_dump(strnatcmp(10, 9)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "41: "; var_dump(strnatcasecmp(new T, "ab")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "42: "; var_dump(strtr(new T, "A", "x")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "43: "; var_dump(strtr(123, 1, 9)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "44: "; var_dump(strtr("abc", "a", new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "45: "; var_dump(strtr("abc", new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "46: "; var_dump(strtr(new N, "a", "b")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "47: "; var_dump(substr_replace(new T, "x", 0, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "48: "; var_dump(substr_replace("abc", new T, 1, 1)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "49: "; var_dump(substr_replace("abc", 9, "1", "1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "50: "; var_dump(substr_replace("abc", "x", 1.0, 1.0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "51: "; var_dump(substr_replace("abc", "x", true, false)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "52: "; var_dump(substr_replace("abc", "x", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "53: "; var_dump(substr_replace("abc", "x", new N)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "54: "; var_dump(substr_replace(new N, "x", 0)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "55: "; var_dump(str_replace(new T, "x", "AbAb")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "56: "; var_dump(str_replace("b", new T, "abc")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "57: "; var_dump(str_replace("b", "x", new T)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "58: "; var_dump(str_replace(1, 2, 121)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "59: "; var_dump(str_replace(true, false, "1x1")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "60: "; var_dump(str_replace("a", "b", new N)); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "61: "; var_dump(str_replace(new N, "b", "a")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo "62: "; var_dump(str_replace("a", 1.5, "aa")); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
