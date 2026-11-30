<?php
// trigger_error() at E_USER_ERROR is fatal, with its trace.
echo "a\n";
user_error("e", E_USER_ERROR); // refused here
