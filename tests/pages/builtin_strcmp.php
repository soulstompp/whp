<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(strcmp("a", "b")), " ", v(strcmp("b", "a")), " ", v(strcmp("a", "a")), " ", v(strcmp("a", "z")), " ", v(strcmp("z", "a")), "\n";
echo "2: ", v(strcmp("abc", "ab")), " ", v(strcmp("ab", "abc")), " ", v(strcmp("", "")), " ", v(strcmp("", "a")), " ", v(strcmp("a", "")), " ", v(strcmp("abcdef", "")), "\n";
echo "3: ", v(strcmp("a", "A")), " ", v(strcmp("A", "a")), " ", v(strcmp("Z", "a")), "\n";
echo "4: ", v(strcmp("10", "9")), " ", v(strcmp("9", "10")), " ", v(strcmp(10, 9)), " ", v(strcmp("1e1", "10")), " ", v(strcmp(1.0, "1")), "\n";
echo "5: ", v(strcmp("a\0", "a")), " ", v(strcmp("a", "a\0")), " ", v(strcmp("a\0b", "a\0c")), " ", v(strcmp("\xff", "a")), " ", v(strcmp("\x80", "\x7f")), "\n";
echo "6: ", v(strcmp(true, "1")), " ", v(strcmp(false, "")), " ", v(strcmp(1.5, "1.5")), " ", v(strcmp(-1, "-1")), "\n";
echo "7: ", v(strcmp("h\xc3\xa9", "he")), "\n";
echo "8: ", v(strcmp("apple", "apricot")), " ", v(strcmp("aaa", "aab")), " ", v(strcmp("b", "aaaa")), "\n";
