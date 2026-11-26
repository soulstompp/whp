<?php
function f() { $_SERVER['x15'] = 1; $n = '_SERVER'; $$n = 'local'; return $_SERVER['x15'] . $$n; }
echo "a\n";
echo f(), "\n";
echo "b\n";
