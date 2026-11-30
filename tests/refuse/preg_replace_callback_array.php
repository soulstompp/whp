<?php
function up($m) {
    return strtoupper($m[0]);
}
echo "before\n";
echo preg_replace_callback_array(['/b/' => 'up'], 'abc'), "\n"; // refused here
