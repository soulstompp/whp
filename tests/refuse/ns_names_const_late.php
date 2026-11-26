<?php
namespace A;
\define('L', 'global L');
for ($i = 0; $i < 2; $i++) {
    echo "1.$i: ", L, "\n";
    if ($i == 0) { \define('A\L', 'A\L'); } // refused here
}
echo "2: ", L, " (new site)\n";
