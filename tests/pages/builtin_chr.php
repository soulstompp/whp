<?php
function v($x) { return var_export($x, true); }
echo "1: ", v(chr(65)), " ", v(chr(97)), " ", v(chr(48)), " ", v(chr(32)), " ", v(chr(126)), "\n";
echo "2: ", v(chr(0)), " ", v(chr(10)), " ", v(chr(9)), " ", v(chr(127)), " ", v(chr(128) === "\x80"), " ", v(chr(255) === "\xff"), "\n";
echo "3: ", v(strlen(chr(0))), " ", v(chr(65) . chr(66)), " ", v(chr("65")), " ", v(chr(true)), " ", v(chr(false) === "\0"), " ", v(chr(65.0)), "\n";
echo "4: ", v(chr(" 66")), " ", v(chr("66 ")), "\n";
