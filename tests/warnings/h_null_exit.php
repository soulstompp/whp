<?php
// A handler that exits for the deprecation of a null: the built-in never runs.
function hy($n, $s) { echo "hy $s\n"; exit(3); }
set_error_handler('hy');
echo "a\n";
echo strlen(null), "never\n";
