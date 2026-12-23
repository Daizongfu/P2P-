use crate::file::{DownloadStatus, File, FileDisplayContext};
use harddrive_party_shared::ui_messages::UploadInfo;
use leptos::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Default)]
pub struct Uploads(BTreeMap<(harddrive_party_shared::PeerId, String), (u32, RwSignal<File>)>);

impl Uploads {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn upsert(&mut self, upload: UploadInfo) {
        let key = (upload.peer.id, upload.path.clone());
        if let Some(existing) = self.0.get_mut(&key) {
            existing.0 = upload.request_id;
            existing.1.update(|file| {
                file.size = Some(upload.total_size);
                file.download_status.set(DownloadStatus::Uploading {
                    bytes_read: upload.bytes_read,
                    total_size: upload.total_size,
                    speed: upload.speed as u64,
                });
            });
        } else {
            self.0.insert(key, (upload.request_id, RwSignal::new(upload.into())));
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &RwSignal<File>> {
        self.0.values().map(|(_, file)| file)
    }

    pub fn tasks(&self) -> Vec<(u32, RwSignal<File>)> {
        self.0.values().map(|(id, file)| (*id, *file)).collect()
    }

    pub fn remove(&mut self, request_id: u32) {
        self.0.retain(|_, (id, _)| *id != request_id);
    }
}

#[component]
pub fn UploadRow(
    upload: RwSignal<File>,
    request_id: u32,
    speed_history: ReadSignal<std::collections::HashMap<(harddrive_party_shared::PeerId, String), Vec<u64>>>,
) -> impl IntoView {
    view! {
        {move || {
            let file = upload.get();
            let history = speed_history
                .get()
                .get(&(file.peer.id, file.name.clone()))
                .cloned()
                .unwrap_or_default();
            view! {
                <File file is_shared=true context=FileDisplayContext::Transfer upload_request_id=request_id speed_history=history />
            }
        }}
    }
}
