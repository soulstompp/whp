<?php
// A class constant split across lines whose class is declared as the page runs: whether PHP
// worked it out as it compiled the page, putting the operator on the class's line, hangs on
// what ran before the page was compiled.
if (true) { class Cond { const K = 1; } }
try {
    $x = [] + Cond
      ::
      K; // refused here
} catch (TypeError $e) { echo $e->getLine(), "\n"; }
