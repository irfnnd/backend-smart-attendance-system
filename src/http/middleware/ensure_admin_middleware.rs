use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::{User, UserPolicy};

#[middleware]
pub async fn ensure_admin(request: Request, next: Next) -> laravel::Result<Response> {
    let user = request.user::<User>().await?.or_abort(401)?;

    user.authorize(UserPolicy::access_admin, ()).await?;

    Ok(next.run(request).await)
}
