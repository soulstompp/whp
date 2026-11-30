<?php
namespace A;
\define('L', 'global L');
echo "c1: ", L, "\n";
\define('A\L', 'A\L'); // refused here
echo "c2: ", L, "\n";
function body() { return L; }
echo "c3: ", body(), "\n";
