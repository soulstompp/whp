<?php
function r(): int { return "2.5"; } // refused here
echo "a\n";
var_dump(r());
echo "b\n";
