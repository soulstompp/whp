<?php require __DIR__ . '/plugin.php';
// A plugin's own throwable, thrown by the plugin and caught by nothing: printed as PHP prints it.
echo "before\n";
function inner(string $why) {
    WhpTest\oops($why, 'LATE');
}
inner('nobody caught it');
echo "never\n";
