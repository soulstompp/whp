<?php
function v($x) { return var_export($x, true); }
echo "23: "; try { json_encode(NAN, JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo get_class($e), " ", $e->getCode(), " ", $e->getMessage(), " "; } echo json_last_error(), "\n"; // refused here
