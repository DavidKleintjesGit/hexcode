use laravel::prelude::*;

use crate::usage::actions::RecordUsageMeasurementAction;
use crate::usage::objects::{UsageMeasurementInput, UsageMeasurementObject};
use crate::usage::repositories::{TokenLogRepository, UsageMeasurementRepository};

pub async fn store(
    usage_measurement_repository: Inject<dyn UsageMeasurementRepository>,
    token_log_repository: Inject<dyn TokenLogRepository>,
    Valid(input): Valid<UsageMeasurementInput>,
) -> laravel::Result<Redirect> {
    RecordUsageMeasurementAction {
        usage_measurement_object: UsageMeasurementObject::from(input),
        now: laravel::now().timestamp(),
    }
    .handle(&*usage_measurement_repository, &*token_log_repository)
    .await?;
    Ok(Redirect::back())
}
