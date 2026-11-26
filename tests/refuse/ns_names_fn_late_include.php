<?php
namespace A;
function call() { return str_repeat("x", 2); }
echo "1: ", call(), "\n";
include __DIR__ . '/inc/declares_a_str_repeat.php';
echo "2: ", call(), " (same call site, after include declared A\\str_repeat)\n";
echo "3: ", str_repeat("y", 2), "\n";
// refused at line 3
