<?php
var_dump(trigger_error("n1"));
var_dump(trigger_error("w1", E_USER_WARNING));
var_dump(trigger_error("d1", E_USER_DEPRECATED));
var_dump(user_error("n2", E_USER_NOTICE));
trigger_error("with <html> & \"quotes\"\nand a newline", E_USER_WARNING);
trigger_error("", E_USER_NOTICE);
try { trigger_error("w", E_WARNING); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
try { trigger_error("w", 0); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
function inside() { trigger_error("from fn", E_USER_WARNING); }
inside();
echo "before fatal\n";
trigger_error("e1", E_USER_ERROR); // refused here
echo "after fatal\n";
