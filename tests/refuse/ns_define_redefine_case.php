<?php namespace A; define('A\K', 1); var_dump(define('a\K', 2)); echo \A\K, "\n"; // refused here
