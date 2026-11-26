<?php
function r(): int { return 1.5; } // refused here
echo "a\n";
var_dump(r());
echo "b\n";
