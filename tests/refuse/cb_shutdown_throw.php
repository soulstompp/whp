<?php
register_shutdown_function(function () { echo "one "; throw new Exception("boom"); });
register_shutdown_function(function () { echo "two "; });
echo "end\n";
