<?php
// pcre.recursion_limit lowered while the page runs: the matches after it are refused, and the
// ones before it run.
var_dump(preg_split('/(\d*)/', 'ab2c3u'));
ini_set('pcre.recursion_limit', 1);
var_dump(preg_split('/(\d*)/', 'ab2c3u')); // refused here
var_dump(preg_last_error_msg());
