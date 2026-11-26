<?php
namespace A;
function one() { return strlen("abc"); }
function two() { return strlen("abc"); }
echo "b1: ", one(), "\n";
if (true) { function strlen($s) { return "A\\strlen"; } } // refused here
echo "b2: ", two(), "\n";
echo "b3: ", strlen("abc"), "\n";
