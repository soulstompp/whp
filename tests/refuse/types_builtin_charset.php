<?php
echo "a\n";
var_dump(htmlspecialchars("a", ENT_QUOTES, "five")); // refused here
echo "b\n";
