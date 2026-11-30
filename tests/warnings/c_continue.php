<?php
// `continue` aimed at a switch breaks out of it, and PHP names the level outside it where there
// is one; a case ending in `;` runs as one ending in `:`.
switch (1) { case 1: echo "a"; continue; echo "never"; }
echo "\n";
foreach ([1, 2] as $i) { switch ($i) { case 1: switch (2) { case 2: continue 2; } echo "x"; } echo $i; }
echo "\n";
switch (1) { case 1: foreach ([1] as $j) { continue; } echo "b"; }
switch (1) { default; echo "d"; }
switch (1) { case 1
; echo "e"; }
switch (1):
    case 1;
        echo "f";
endswitch;
echo "\n";
switch (1) { case 1: switch (2) { case 2: continue; } echo "y"; }
foreach ([1] as $i) { switch ($i) { case 1: continue 1; } }
while (true) { switch (1) { case 1: switch (2) { case 2: continue 2; } } break; }
switch (1) { case 1: switch (2) { case 2: continue 2; } echo "never"; }
function inside() { for ($k = 0; $k < 2; $k++) { switch ($k) { case 0: continue; } echo $k; } }
inside();
echo "\nz\n";
