<?php
// The deprecations PHP raises at startup are masked by error_reporting as the files and flags
// leave it; those a page raises after, by the level then.
echo "page\n";
var_dump(ini_set('assert.exception', '0'));
error_reporting(E_ALL);
var_dump(ini_set('assert.warning', '0'));
echo "end\n";
