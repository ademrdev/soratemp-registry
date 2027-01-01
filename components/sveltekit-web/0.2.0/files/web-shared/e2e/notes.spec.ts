import { expect, test } from '@playwright/test';

// One happy-path pass through the whole slice against the real binary:
// create -> list -> detail -> deep-link reload -> edit -> delete. Titles
// are unique per run so the test does not depend on an empty database.
test('notes CRUD with deep-link reload', async ({ page }) => {
	const title = `E2E note ${Date.now()}`;
	const editedTitle = `${title} (edited)`;

	await page.goto('/');
	await page.getByLabel('Title').fill(title);
	await page.getByLabel('Body').fill('Created by Playwright');
	await page.getByRole('button', { name: 'Create note' }).click();

	const noteLink = page.getByRole('link', { name: new RegExp(title) });
	await expect(noteLink).toBeVisible();
	await noteLink.click();

	await expect(page).toHaveURL(/\/notes\/.+/);
	await expect(page.getByRole('heading', { name: title })).toBeVisible();

	// Reloading the deep link must serve the SPA shell and refetch the note.
	await page.reload();
	await expect(page.getByRole('heading', { name: title })).toBeVisible();
	await expect(page.getByLabel('Title')).toHaveValue(title);

	await page.getByLabel('Title').fill(editedTitle);
	await page.getByRole('button', { name: 'Save changes' }).click();
	await expect(page.getByRole('heading', { name: editedTitle })).toBeVisible();

	await page.getByRole('button', { name: 'Delete note' }).click();
	await expect(page).toHaveURL('/');
	await expect(page.getByRole('link', { name: new RegExp(editedTitle) })).toHaveCount(0);
});
