use crate::{AppContext, ErrorMessage, Peer, SuccessMessage};
use leptos::{
    either::{Either, EitherOf3},
    prelude::*,
};
use thaw::*;

#[component]
pub fn Shares(
    add_or_remove_share_message: ReadSignal<Option<Result<String, String>>>,
    home_dir: ReadSignal<Option<String>>,
) -> impl IntoView {
    let app_context = use_context::<AppContext>().unwrap();
    let app_context_for_peer = app_context.clone();

    let home_dir_if_exists = move || {
        let home_dir_option = home_dir.get();
        home_dir_option.unwrap_or_default()
    };

    let add_share_value = RwSignal::new(home_dir_if_exists());
    Effect::new(move || {
        if let Some(home_dir) = home_dir.get() {
            if add_share_value.with_untracked(|value| value.is_empty()) {
                add_share_value.set(home_dir);
            }
        }
    });

    let context = app_context.clone();
    let add_share = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let dir_to_share = add_share_value.get();
        let dir_to_share = dir_to_share.trim();
        if !dir_to_share.is_empty() {
            context.add_share(dir_to_share.to_string());
        }
        add_share_value.set(home_dir_if_exists());
    };

    view! {
        <h2 class="text-xl">"共享文件"</h2>
        <Flex vertical=true>
            <form class="share-form" on:submit=add_share>
                <p class="section-intro">
                    "添加本地文件夹，让已连接的设备可以访问其中的文件。"
                </p>
                <Flex class="form-row">
                    <Input value=add_share_value placeholder="文件夹路径">
                        <InputPrefix slot>
                            <Icon icon=icondata::AiFolderAddOutlined />
                        </InputPrefix>
                    </Input>
                    <Button
                        on:click=move |_| {
                            let context = app_context.clone();
                            let value = add_share_value;
                            wasm_bindgen_futures::spawn_local(async move {
                                if let Ok(Some(path)) = context.client.get_untracked().select_folder().await {
                                    value.set(path);
                                }
                            });
                        }
                    >
                        "浏览文件夹"
                    </Button>
                    <Button button_type=ButtonType::Submit>"添加共享文件夹"</Button>
                </Flex>
            </form>

            // TODO could use <Show> here
            {move || {
                match add_or_remove_share_message.get() {
                    Some(Ok(message)) => {
                        EitherOf3::A(
                            view! {
                                <span>
                                    <SuccessMessage message />
                                </span>
                            },
                        )
                    }
                    Some(Err(message)) => {
                        EitherOf3::B(
                            view! {
                                <span>
                                    <ErrorMessage message>
                                        <span />
                                    </ErrorMessage>
                                </span>
                            },
                        )
                    }
                    None => EitherOf3::C(view! { <span></span> }),
                }
            }}
            {move || {
                match app_context_for_peer.own_peer.get() {
                    Some(peer) => Either::Left(view! { <Peer peer is_self=true /> }),
                    None => Either::Right(view! { <span /> }),
                }
            }}
        </Flex>
    }
}
