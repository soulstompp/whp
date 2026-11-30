<?php
// func_num_args() as a shutdown function runs with no frame under it. // refused at line 4
register_shutdown_function("func_num_args");
echo "Done\n";
