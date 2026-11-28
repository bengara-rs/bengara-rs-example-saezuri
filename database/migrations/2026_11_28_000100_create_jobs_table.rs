//! キューの表。Laravel の `create_jobs_table` に当たります。
//!
//! 通知のメールは、キューに積んでから別のプロセス（`cargo artisan queue:work`）で送ります。

use bengara::prelude::*;

pub fn up(schema: &mut Schema) {
    // jobs（積んだジョブ）と failed_jobs（諦めたジョブ）の 2 つを作る。
    Queue::define(schema);
}

pub fn down(schema: &mut Schema) {
    schema.drop_if_exists(bengara::queue::TABLE);
    schema.drop_if_exists(bengara::queue::FAILED_TABLE);
}
