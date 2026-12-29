use laravel::{auth::Authenticate, prelude::*};

use crate::http::handlers::{auth, product_imports, products, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/login", auth::show_login);
    route.post("/login", auth::login);

    route.get("/register", auth::show_register);
    route.post("/register", auth::sign_up);

    route.middleware(Authenticate).group(|r| {
        r.get("/products", products::index);
        r.get("/products/{product}", products::show);
        r.post("/products/imports", product_imports::store);
    });

    route.fallback(async || laravel::abort(404));
}
