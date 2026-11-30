<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(trim("  ab  ")), " ", v(trim("\t\n\r\0\x0Bab\x0B\0\r\n\t")), " ", v(trim("\x0Cab\x0C")), " ", v(trim("\xA0ab\xA0")), "\n";
echo "2: ", v(trim("")), " ", v(trim("   ")), " ", v(trim("a b")), " ", v(trim(" a b ")), "\n";
echo "3: ", v(trim("xxabxx", "x")), " ", v(trim("xyabyx", "xy")), " ", v(trim("abc", "")), " ", v(trim("  ab  ", "")), " ", v(trim("abba", "ab")), "\n";
echo "4: ", v(trim("abcxyzcba", "a..c")), " ", v(trim("0123abc9", "0..9")), " ", v(trim("a-b", "-")), " ", v(trim("-a-", "a-")), "\n";
echo "5: ", v(trim("..ab..", ".")), " ", v(trim("a.b", "a.b")), "\n";
echo "6: ", v(trim(123)), " ", v(trim(1.50)), " ", v(trim(true)), " ", v(trim(false)), " ", v(trim(12321, "1")), " ", v(trim(-1, "-")), "\n";
echo "7: ", v(trim("\xc3\xa9a\xc3\xa9", "\xc3\xa9")), " ", v(trim("\xc3\xa9a\xc3\xa9", "\xa9")), " ", v(trim("\0a\0", "\0")), "\n";
echo "8: ", v(trim("a", "a")), " ", v(trim("aaa", "a")), "\n";
echo "9: ", v(trim("\x00..\x1Fab", "\x00..\x1F")), " ", v(trim("ABCab", "A..Z")), " ", v(trim("abc", "c..c")), " ", v(trim("aXb", "a..a")), "\n";
echo "10: ", v(trim(" \n x \n ")), " ", v(trim("\r\n")), " ", v(trim("\x0B")), " ", v(trim(" \0")), "\n";
