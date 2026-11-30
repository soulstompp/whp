<?php
// A float literal joined to a string as the page is read is written at the precision then.
echo "x" . 0.123456, "\n";
$f = 0.123456;
echo "x" . $f, "\n";
const C = "c" . 0.123456;
echo C, " ", 0.123456 . "", " ", "x" . 1.5 . "y" . 2.25, "\n";
