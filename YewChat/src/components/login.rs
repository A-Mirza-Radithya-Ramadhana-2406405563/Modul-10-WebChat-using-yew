use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| *user.username.borrow_mut() = (*username).clone())
    };

    html! {
       <div class="bg-gray-800 flex w-screen">
            <div class="container mx-auto flex flex-col justify-center items-center">
                <div class="mb-6 text-center text-white">
                    <div class="text-3xl font-bold">{"YewChat"}</div>
                    <div class="mt-2 text-sm text-gray-300">{"Masuk dulu, lalu mulai ngobrol santai."}</div>
                </div>
                <form class="m-4 flex rounded-lg bg-white p-2 shadow-lg">
                    <input {oninput} class="rounded-l-lg p-4 text-gray-800 outline-none" placeholder="Username" />
                    <Link<Route> to={Route::Chat}> <button {onclick} disabled={username.len()<1} class="px-8 rounded-r-lg bg-blue-600 text-white font-bold p-4 uppercase border-blue-600 border-t border-b border-r disabled:bg-gray-400" >{"Go Chatting!"}</button></Link<Route>>
                </form>
            </div>
        </div>
    }
}
