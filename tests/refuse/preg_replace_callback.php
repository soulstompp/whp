<?php
function up($m) {
    return strtoupper($m[0]);
}
echo preg_replace('/b/', 'B', 'abc'), "\n";
echo preg_replace_callback('/b/', 'up', 'abc'), "\n"; // refused here
