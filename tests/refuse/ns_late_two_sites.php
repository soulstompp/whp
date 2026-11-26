<?php
namespace A;
echo "site1: ", strlen("abc"), "\n";
if (true) { function strlen($s) { return "A\\strlen"; } } // refused here
echo "site2: ", strlen("abc"), "\n";
echo "site3: ", strlen("abcd"), "\n";
$x = "abc";
echo "site4: ", strlen($x), "\n";
