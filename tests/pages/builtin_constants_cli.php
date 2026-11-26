<?php
// The constants PHP gives its command line otherwise than its server.
echo "PHP_SAPI: "; var_dump(PHP_SAPI);
echo "PHP_CLI_PROCESS_TITLE: "; var_dump(PHP_CLI_PROCESS_TITLE);
echo "defined: "; var_dump(defined("STDIN"), defined("PHP_CLI_PROCESS_TITLE"));
