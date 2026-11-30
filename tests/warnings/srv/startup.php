<?php
// What PHP's request startup warned of, before the page: what each source kept, and the
// message error_get_last() holds.
echo "page start\n";
echo count($_GET), " ", count($_POST), " ", count($_COOKIE), " ", count($_FILES), "\n";
$e = error_get_last();
echo $e === null ? "none" : "{$e['type']} {$e['message']} {$e['file']} {$e['line']}", "\n";
echo "end\n";
