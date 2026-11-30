<?php
// func_get_args() as a shutdown function runs with no frame under it. // refused at line 4
register_shutdown_function("func_get_args");
echo "Done\n";
